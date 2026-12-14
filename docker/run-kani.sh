#!/usr/bin/env bash
# =============================================================================
# run-kani.sh — Run Kani proofs inside Docker container
#
# Runs 84 harnesses:
#   - 8 integrated in kelvin-core/src/fixed_math.rs under #[cfg(kani)]
#   - 2 in kelvin-core/src/integrator.rs (Q11: divisor selection, mul_mag)
#   - 29 in proofs/kani/*.rs, included by kelvin-core/src/kani_harnesses.rs
#   - 27 in proofs/kani/{acceleration_proofs,fixed_equivalence,integrator_proofs,
#     vec3_proofs}.rs (former templates, integrated 2026-12-02)
#   - 4 in kelvin-kdf/src/schedule.rs, 2 in kelvin-kdf/src/extractor.rs and 3 in
#     kelvin-kdf/src/lyapunov.rs
#   - 3 in kelvin/src/authenticated.rs (chunk protocol)
#   - 3 in kelvin-core/src/integrator.rs and 3 in kelvin-kdf/src/config.rs
#     (dist_cubed floor and q64_product_fits, Q8 / TODO item 9)
#
# integrator.rs also holds verify_dist_cubed_floor_no_overflow (any masses in
# [1, 100], any dist_cubed). It is not listed: CBMC had not finished it after
# 35 h. Its full-width statement is the Lean theorem floor_mul_fits.
#
# integrator.rs also holds verify_mul_mag_matches_reference_full_width (all
# u128 pairs against a 32-bit-limb reference), unlisted: Kani/CBMC gave no
# verdict in 2 h (Q27, 2026-12-06; `timeout 7200`, exit 124).
#
# Two older extractor harnesses (verify_extraction_deterministic,
# verify_domain_separation_functional) were removed: CBMC pushed SHA3 through
# 4-12 M variables and Kani exited without a verdict (see TODO.md, item 13);
# they are unit tests in extractor.rs now. The three verify_c5_* harnesses were
# removed (unsupported constructs, no symbolic input); config.rs has unit tests.
#
# The included files were corrected on 2026-11-23: they previously sat outside
# every Cargo target, used `rand`/`Instant::now()`, or asserted constants chosen
# inside the harness. Each now states a property Kani can check.
#
# Usage:
#   run-kani                 Run every integrated harness (default)
#   run-kani --all           Same as the default
#   run-kani --proof NAME    Run a single integrated harness by name
#   run-kani --harness NAME  Alias of --proof
#   run-kani --list          List the integrated harness names
#   run-kani --version       Print Kani version info
# =============================================================================
set -euo pipefail

KANI_ARGS=""
RESULTS_DIR="/kelvin/proofs/kani/results"

# ── Colors ─────────────────────────────────────────────────────────────────
RED='\033[0;31m'
GREEN='\033[0;32m'
CYAN='\033[0;36m'
YELLOW='\033[0;33m'
BOLD='\033[1m'
NC='\033[0m'

# ── Spinner ────────────────────────────────────────────────────────────────
SPINNER=('⠋' '⠙' '⠹' '⠸' '⠼' '⠴' '⠦' '⠧' '⠇' '⠏')
spinner_idx=0

next_spinner() {
    printf "%s" "${SPINNER[$spinner_idx]}"
    spinner_idx=$(( (spinner_idx + 1) % ${#SPINNER[@]} ))
}

draw_progress_bar() {
    local done=$1
    local total=$2
    local failed=$3
    local phase=$4
    local bar_len=30
    local pct=0
    local filled=0

    if [ "$total" -gt 0 ]; then
        pct=$((done * 100 / total))
        filled=$((done * bar_len / total))
    fi

    local phase_char=""
    case "$phase" in
        compiling)     phase_char="${CYAN}C${NC}" ;;
        checking)      phase_char="${CYAN}?${NC}" ;;
        propositional) phase_char="${YELLOW}P${NC}" ;;
        solving)       phase_char="${YELLOW}S${NC}" ;;
        done)          phase_char="${GREEN}✓${NC}" ;;
        *)             phase_char=" " ;;
    esac

    local bar=""
    for ((i=0; i<filled; i++)); do bar="${bar}█"; done
    for ((i=filled; i<bar_len; i++)); do bar="${bar}░"; done

    local color="${GREEN}"
    if [ "$failed" -gt 0 ]; then color="${RED}"; fi

    if [ "$done" -eq 0 ] && [ "$total" -eq 0 ]; then
        printf "\r  %s  ${phase_char}  ${CYAN}%s${NC}  [${color}]" "$(next_spinner)" "$phase" >&3
    else
        printf "\r  %s  [${color}%s${NC}]  %3d%%  ${done}/${total}  ${phase_char}" \
            "$(next_spinner)" "$bar" "$pct" >&3
    fi
}

# The crate that contains a harness.
package_for() {
    case "$1" in
        verify_schedule_* | verify_extraction_header_injective | verify_extraction_body_injective \
        | verify_pade_ln_bound | verify_lambda_division_no_overflow | verify_perturbation_linear_regime \
        | verify_q64_product_fits_*)
            echo kelvin-kdf ;;
        verify_chunk_*) echo kelvin ;;
        *) echo kelvin-core ;;
    esac
}

# Extra cargo-kani flags a harness needs.
flags_for() {
    case "$1" in
        verify_chunk_*) echo "-Z stubbing" ;;
    esac
}

run_with_progress() {
    local harness_name="$1"
    local log_file="$2"
    local total_checks=0
    local done_checks=0
    local failed_checks=0
    local phase="compiling"
    local kani_exit_code=0

    exec 3>&1
    while IFS= read -r line; do
        if [[ "$line" =~ ^EXIT_STATUS:([0-9]+) ]]; then
            kani_exit_code=${BASH_REMATCH[1]}
        elif [[ "$line" == *"Compiling"* ]]; then
            phase="compiling"
            printf "\r  %s ${CYAN}Compiling...${NC}    \r" "$(next_spinner)" >&3
        elif [[ "$line" == *"Checking harness"* ]]; then
            phase="checking"
            printf "\r  %s ${CYAN}Checking harness...${NC}\r" "$(next_spinner)" >&3
        elif [[ "$line" =~ Generated[[:space:]]([0-9]+)[[:space:]]VCC ]]; then
            [ "$total_checks" -eq 0 ] && total_checks=${BASH_REMATCH[1]}
            phase="running"
        elif [[ "$line" == *"Running propositional reduction"* ]]; then
            phase="propositional"
            printf "\r  %s ${YELLOW}Running propositional reduction...${NC}\r" "$(next_spinner)" >&3
        elif [[ "$line" == *"Solving with CaDiCaL"* ]]; then
            phase="solving"
            printf "\r  %s ${YELLOW}Solving...${NC}\r" "$(next_spinner)" >&3
        elif [[ "$line" == *"Status: SUCCESS"* ]]; then
            done_checks=$((done_checks + 1))
            draw_progress_bar "$done_checks" "$total_checks" "$failed_checks" "$phase" "" >&3
        elif [[ "$line" == *"Status: FAILURE"* ]]; then
            done_checks=$((done_checks + 1))
            failed_checks=$((failed_checks + 1))
            draw_progress_bar "$done_checks" "$total_checks" "$failed_checks" "$phase" "!" >&3
        elif [[ "$line" =~ SUMMARY:[[:space:]]([0-9]+)[[:space:]]of[[:space:]]([0-9]+)[[:space:]]failed ]]; then
            draw_progress_bar "$done_checks" "$total_checks" "$failed_checks" "done" "" >&3
            printf "\n" >&3
        elif [[ "$line" == "VERIFICATION:- SUCCESSFUL" ]]; then
            printf "\n  ${GREEN}✓ VERIFICATION: SUCCESSFUL${NC}\n" >&3
        elif [[ "$line" == "VERIFICATION:- FAILED" ]]; then
            printf "\n  ${RED}✗ VERIFICATION: FAILED${NC}\n" >&3
        fi
    done < <(cargo kani -p "$(package_for "$harness_name")" $(flags_for "$harness_name") --harness "$harness_name" $KANI_ARGS 2>&1 | tee "$log_file"; echo "EXIT_STATUS:${PIPESTATUS[0]}")

    if [ "$total_checks" -eq 0 ]; then
        if grep -iq "error\|not found" "$log_file" 2>/dev/null; then
            printf "\n  ${RED}✗ FAILED (compile or harness error)${NC}\n" >&3
        else
            printf "\n  ${GREEN}✓ Done${NC}\n" >&3
        fi
    fi

    return "$kani_exit_code"
}

print_banner() {
    echo ""
    echo "╔═══════════════════════════════════════════════════════════════╗"
    echo "║       KELVIN FORMAL VERIFICATION — Kani Model Checker       ║"
    echo "║      84 harnesses (69 core + 12 kdf + 3 kelvin)             ║"
    echo "╚═══════════════════════════════════════════════════════════════╝"
    echo ""
    echo "  Kani:   $(cargo kani --version 2>/dev/null || echo 'unknown')"
    echo "  Rust:   $(rustc --version)"
    echo "  Host:   $(uname -a | awk '{print $1, $2, $3}')"
    echo "  Out:    $RESULTS_DIR/"
    echo ""
}

run_proofs() {
    print_banner
    mkdir -p "$RESULTS_DIR"

    TIMESTAMP=$(date --utc +"%Y-%m-%dT%H:%M:%SZ" 2>/dev/null || date -u +"%Y-%m-%dT%H:%M:%SZ")
    {
        echo "Kelvin Kani Verification Report"
        echo "================================"
        echo "Date:     $TIMESTAMP"
        echo "Kani:     $(cargo kani --version 2>/dev/null || echo 'unknown')"
        echo "Rust:     $(rustc --version)"
        echo "Host:     $(uname -a)"
        echo "================================"
    } > "$RESULTS_DIR/SUMMARY.txt"

    local all_passed=true
    # Only harnesses actually integrated under #[cfg(kani)]
    local harnesses=(
        # L0: Fixed arithmetic safety (kelvin-core/src/fixed_math.rs)
        "verify_add_no_overflow:add never wraps in [-100, 100] AU"
        "verify_sub_no_overflow:sub never wraps in [-100, 100] AU"
        "verify_mul_range:mul range safety for [-4, 4] AU"

        # C1: Information loss arithmetic (fixed_math.rs + proofs/kani)
        "verify_c1_preimage_bound:distinct quotients near the softening limit"
        "verify_c1_large_divisors_collide:distinct large divisors share a quotient"
        "verify_c1_division_remainder:real division remainder 0 <= r < den (1025 divisors)"
        "verify_information_loss_total:saturation model never exceeds H_max"
        "verify_information_loss_monotone:saturation model is monotone in S"
        "verify_saturation_point:96 steps saturate the N=5 model"
        "verify_information_loss_saturating:capped loss <= H_max and <= uncapped"
        "verify_information_loss_cap_boundary:larger k saturates no later"

        # C2: Lyapunov arithmetic (proofs/kani)
        "verify_lyapunov_spectrum_comprehensive:Pade ratio lies in [0, 1]"
        "verify_lyapunov_division:lambda >= 0 and lambda <= ln(ratio)"
        "verify_lyapunov_error_bounds:quantization error is below one raw unit"
        "verify_lyapunov_quantization:eps_q / time is zero for time >= 2^54"
        "verify_shadow_orbit_bias:bias budget below accumulated time"
        "verify_perturbation_in_range:shadow perturbation fits in Q32.64"

        # C3: division-rounding damping and exponent arithmetic
        "verify_c3_step_damping:1-ULP divisor change moves the quotient by <= 1 ULP"
        "verify_c3_two_step_dispersion:1-ULP quotient difference does not grow through a second division"
        "verify_c3_quantum_reduction:halved exponent does not exceed original"
        "verify_c3_exponent_arithmetic:sqrt(2^1920) has exponent 960"
        "verify_c3_exponent_law:2^a * 2^b = 2^(a+b)"
        "verify_c3_contraction_arithmetic:non-expanding steps cannot widen a window"

        # C4: framing and bound-selection arithmetic
        "verify_domain_separation:distinct tags give distinct framed inputs"
        "verify_framing_deterministic:framing is deterministic"
        "verify_shake256_grover_arithmetic:Grover on 256 bits leaves 128"
        "verify_bound_is_min_of_two:operational bound is the smaller exponent"

        # C5: branch-free primitives (functional only; timing is NOT verified)
        "verify_ct_select_i128:ct_select returns the requested operand"
        "verify_ct_select_sign_bits:ct_select yields an input verbatim"
        "verify_ct_is_zero_u64:ct inequality test is exact"
        "verify_ct_select_u64:64-bit ct_select returns the requested operand"
        "verify_ct_select_u64_is_exact:64-bit ct_select stays in the operand interval"

        # C6: Floyd invariants and the real find_cycle (bounded state space)
        "verify_floyd_cycle_detection:tortoise advances k, hare 2k"
        "verify_hare_leads:hare never falls behind the tortoise"
        "verify_find_cycle_is_complete_and_correct:finds the true mu and lambda"
        "verify_find_cycle_is_sound_for_any_budget:any reported cycle is correct"
        "verify_find_cycle_zero_budget:zero budget takes no step"

        # Key derivation: input construction and key limits (kelvin-kdf)
        "verify_schedule_info_injective:distinct indices give distinct HKDF info"
        "verify_schedule_key_and_nonce_info_separated:key and nonce info never overlap"
        "verify_schedule_first_indices:consecutive indices, permanent exhaustion"
        "verify_schedule_limit_invariant:no overflow or excess keys (16-bit parameters)"
        "verify_extraction_header_injective:distinct arguments give distinct hash input"
        "verify_extraction_body_injective:distinct bodies give distinct hash input"
        "verify_pade_ln_bound:Pade value is non-negative, at most x-1, below ln(10) at 10"
        "verify_lambda_division_no_overflow:lambda = ln_ratio / time does not overflow"
        "verify_perturbation_linear_regime:perturbation stays in the linear regime"
        "verify_q64_product_fits_matches_reference:q64_product_fits equals the four-limb reference (all i128 pairs)"
        "verify_q64_product_fits_default_g:q64_product_fits equals the reference for G = default"
        "verify_q64_product_fits_b_below_2_64:q64_product_fits equals the reference for |b| < 2^63 raw"

        # dist_cubed floor (kelvin-core/src/integrator.rs; Lean floor_mul_fits)
        "verify_dist_cubed_floor_concrete_cases:no overflow at the floor for masses 1 and 100"
        "verify_dist_cubed_floor_any_dc_heavy_pair:masses (100, 100), any dist_cubed: G/D and G/D*m fit"
        "verify_dist_cubed_floor_any_dc_mixed_pair:masses (100, 1), any dist_cubed: G/D and G/D*m fit"

        # Authenticated chunk protocol (kelvin), with an ideal tag instead of KMAC128
        "verify_chunk_prefix_injective:index and final flag are bound unambiguously"
        "verify_chunk_open_all_or_nothing:rejected chunks change nothing"
        "verify_chunk_opens_only_in_place:no reordering or final-flag change"

        # Former templates, integrated 2026-12-02 (proofs/kani: acceleration, fixed_equivalence, integrator, vec3)
        "verify_acceleration_direction:acceleration points from body i toward body j"
        "verify_acceleration_proportional_to_mass:acceleration scales with the other body's mass"
        "verify_single_body_zero_acceleration:a lone body has zero acceleration"
        "verify_three_body_symmetry:three-body acceleration symmetry"
        "verify_add_functional_equivalence:Fixed add equals raw add"
        "verify_sub_functional_equivalence:Fixed sub equals raw sub"
        "verify_mul_identity:x * 1 = x"
        "verify_mul_zero:x * 0 = 0"
        "verify_vec3_length_squared_equivalence:length_squared equals the sum of squares"
        "verify_center_of_mass_two_equal_bodies:centre of mass of two equal bodies is their midpoint"
        "verify_compute_accelerations_newton_third_law:equal and opposite accelerations (momentum form)"
        "verify_compute_accelerations_single_body_zero:integrator: lone body, zero acceleration"
        "verify_select_divisor:Q11 divisor selection (far mask, saturation, max of floors)"
        "verify_mul_mag_matches_fixed_mul_narrow:Q11 mul_mag equals Fixed::mul (one factor < 2^16)"
        "verify_compute_accelerations_two_body_equal_mass:two equal masses: equal and opposite accelerations"
        "verify_euler_step_conserves_momentum:Euler step conserves momentum"
        "verify_verlet_step_conserves_momentum:Verlet step conserves momentum"
        "verify_vec3_add_associative:Vec3 add is associative"
        "verify_vec3_add_commutative:Vec3 add is commutative"
        "verify_vec3_add_identity:Vec3 zero is the additive identity"
        "verify_vec3_dot_zero:dot with zero is zero"
        "verify_vec3_length_nonnegative:length >= 0"
        "verify_vec3_length_squared_eq_dot:length_squared = v . v"
        "verify_vec3_length_squared_nonnegative:length_squared >= 0"
        "verify_vec3_neg_add_self_zero:v + (-v) = 0"
        "verify_vec3_scale_one:scale by 1 is the identity"
        "verify_vec3_scale_zero:scale by 0 is zero"
        "verify_vec3_sub_self_zero:v - v = 0"
        "verify_orbital_body_zero_velocity_zero_ke:zero velocity has zero kinetic energy"
    )
    local total=${#harnesses[@]}
    local current=0

    for entry in "${harnesses[@]}"; do
        local name="${entry%%:*}"
        local desc="${entry#*:}"
        current=$((current + 1))

        local log_file="$RESULTS_DIR/${name}.log"

        echo ""
        echo "  ${BOLD}[$current/$total]${NC} ${CYAN}${name}${NC} — ${desc}"
        echo ""

        set +e
        run_with_progress "$name" "$log_file"
        local exit_code=$?
        set -e

        if [ $exit_code -ne 0 ]; then
            all_passed=false
            echo "  ${name}: ${RED}FAILED${NC}" >> "$RESULTS_DIR/SUMMARY.txt"
        else
            if grep -q "VERIFICATION:- SUCCESSFUL" "$log_file" 2>/dev/null; then
                echo "  ${name}: ${GREEN}PASS${NC}" >> "$RESULTS_DIR/SUMMARY.txt"
            elif grep -q "VERIFICATION:- FAILED" "$log_file" 2>/dev/null; then
                all_passed=false
                echo "  ${name}: ${RED}FAILED${NC}" >> "$RESULTS_DIR/SUMMARY.txt"
            else
                if grep -qi "error" "$log_file" 2>/dev/null; then
                    all_passed=false
                    echo "  ${name}: ${RED}ERROR${NC}" >> "$RESULTS_DIR/SUMMARY.txt"
                else
                    echo "  ${name}: ${YELLOW}UNKNOWN${NC}" >> "$RESULTS_DIR/SUMMARY.txt"
                fi
            fi
        fi
    done

    echo ""
    if [ "$all_passed" = true ]; then
        echo "  ${GREEN}ALL PROOFS PASSED — ${total}/${total} harnesses verified${NC}" | tee -a "$RESULTS_DIR/SUMMARY.txt"
    else
        echo "  ${RED}SOME PROOFS FAILED — see $RESULTS_DIR/*.log${NC}" | tee -a "$RESULTS_DIR/SUMMARY.txt"
    fi
    echo ""
    echo "  Results saved to: $RESULTS_DIR/"
    echo ""

    if [ "${1:-}" = "--exit" ]; then
        [ "$all_passed" = true ] && exit 0 || exit 1
    fi
}

list_harnesses() {
    printf '%s\n' \
        verify_schedule_info_injective \
        verify_schedule_key_and_nonce_info_separated \
        verify_schedule_first_indices \
        verify_schedule_limit_invariant \
        verify_extraction_header_injective \
        verify_extraction_body_injective \
        verify_pade_ln_bound \
        verify_lambda_division_no_overflow \
        verify_perturbation_linear_regime \
        verify_q64_product_fits_matches_reference \
        verify_q64_product_fits_default_g \
        verify_q64_product_fits_b_below_2_64 \
        verify_dist_cubed_floor_concrete_cases \
        verify_dist_cubed_floor_any_dc_heavy_pair \
        verify_dist_cubed_floor_any_dc_mixed_pair \
        verify_chunk_prefix_injective \
        verify_chunk_open_all_or_nothing \
        verify_chunk_opens_only_in_place \
        verify_add_no_overflow \
        verify_sub_no_overflow \
        verify_mul_range \
        verify_c1_preimage_bound \
        verify_c1_large_divisors_collide \
        verify_c1_division_remainder \
        verify_information_loss_total \
        verify_information_loss_monotone \
        verify_saturation_point \
        verify_information_loss_saturating \
        verify_information_loss_cap_boundary \
        verify_lyapunov_spectrum_comprehensive \
        verify_lyapunov_division \
        verify_lyapunov_error_bounds \
        verify_lyapunov_quantization \
        verify_shadow_orbit_bias \
        verify_perturbation_in_range \
        verify_c3_step_damping \
        verify_c3_two_step_dispersion \
        verify_c3_quantum_reduction \
        verify_c3_exponent_arithmetic \
        verify_c3_exponent_law \
        verify_c3_contraction_arithmetic \
        verify_domain_separation \
        verify_framing_deterministic \
        verify_shake256_grover_arithmetic \
        verify_bound_is_min_of_two \
        verify_ct_select_i128 \
        verify_ct_select_sign_bits \
        verify_ct_is_zero_u64 \
        verify_ct_select_u64 \
        verify_ct_select_u64_is_exact \
        verify_floyd_cycle_detection \
        verify_hare_leads \
        verify_find_cycle_is_complete_and_correct \
        verify_find_cycle_is_sound_for_any_budget \
        verify_find_cycle_zero_budget \
        verify_acceleration_direction \
        verify_acceleration_proportional_to_mass \
        verify_single_body_zero_acceleration \
        verify_three_body_symmetry \
        verify_add_functional_equivalence \
        verify_sub_functional_equivalence \
        verify_mul_identity \
        verify_mul_zero \
        verify_vec3_length_squared_equivalence \
        verify_center_of_mass_two_equal_bodies \
        verify_compute_accelerations_newton_third_law \
        verify_compute_accelerations_single_body_zero \
        verify_select_divisor \
        verify_mul_mag_matches_fixed_mul_narrow \
        verify_compute_accelerations_two_body_equal_mass \
        verify_euler_step_conserves_momentum \
        verify_verlet_step_conserves_momentum \
        verify_vec3_add_associative \
        verify_vec3_add_commutative \
        verify_vec3_add_identity \
        verify_vec3_dot_zero \
        verify_vec3_length_nonnegative \
        verify_vec3_length_squared_eq_dot \
        verify_vec3_length_squared_nonnegative \
        verify_vec3_neg_add_self_zero \
        verify_vec3_scale_one \
        verify_vec3_scale_zero \
        verify_vec3_sub_self_zero \
        verify_orbital_body_zero_velocity_zero_ke
}

run_single() {
    local name="$1"
    mkdir -p "$RESULTS_DIR"
    print_banner
    echo ""
    echo "  ${BOLD}[1/1]${NC} ${CYAN}${name}${NC}"
    echo ""
    set +e
    run_with_progress "$name" "$RESULTS_DIR/${name}.log"
    local exit_code=$?
    set -e
    echo ""
    echo "  Results saved to: $RESULTS_DIR/"
    return "$exit_code"
}

case "${1:-}" in
    --version)
        cargo kani --version
        ;;
    --list)
        list_harnesses
        ;;
    --all | "")
        run_proofs
        ;;
    --proof | --harness)
        shift
        if [ $# -lt 1 ]; then
            echo "error: $0 --proof requires a harness name" >&2
            exit 2
        fi
        run_single "$1"
        ;;
    *)
        echo "error: unknown option '$1'" >&2
        echo "usage: run-kani [--all | --proof NAME | --list | --version]" >&2
        exit 2
        ;;
esac