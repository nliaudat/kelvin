//! Corrected Kani harnesses (2026-11-23).
//!
//! Each `include!` pulls in a harness file from `proofs/kani/`. Those files used
//! to sit outside every Cargo target, so `cargo kani` never saw them. Including
//! them here means they are compiled, type-checked and run by
//! `docker/run-kani.sh`.
//!
//! The harnesses were also rewritten: the originals asserted constants chosen
//! inside the harness, used `rand`/`Instant::now()` (unsupported by Kani), or
//! referenced modules that do not exist. Each file now states a property Kani
//! can actually check, and documents what it does *not* establish.
//!
//! This module is only compiled under `cfg(kani)`.
//!
//! Paired files. For C1, C2, C3, C5 and C6 there are two files: a
//! `C<n>_verify_*.rs` and a `verify_*.rs` (`legacy_*` modules below). Both were
//! templates for the same claim, written separately and corrected on
//! 2026-11-23. They are not copies: each holds different harnesses, all listed
//! in `docker/run-kani.sh` (checked 2026-12-04 by diff and by name, Q22), so
//! neither file can be removed without losing harnesses.
//!
//! | Claim | `C<n>_*.rs` (module `c<n>_*`) | `verify_*.rs` (module `legacy_*`) |
//! |---|---|---|
//! | C1 | `verify_information_loss_total`, `_monotone`, `verify_saturation_point` | `verify_information_loss_saturating`, `_cap_boundary` |
//! | C2 | `verify_lyapunov_spectrum_comprehensive`, `verify_lyapunov_division`, `verify_lyapunov_error_bounds` | `verify_lyapunov_quantization`, `verify_shadow_orbit_bias`, `verify_perturbation_in_range` |
//! | C3 | `verify_c3_quantum_reduction`, `verify_c3_exponent_arithmetic` | `verify_c3_exponent_law`, `verify_c3_contraction_arithmetic` |
//! | C5 | `verify_ct_select_i128`, `verify_ct_select_sign_bits`, `verify_ct_is_zero_u64` | `verify_ct_select_u64`, `verify_ct_select_u64_is_exact` |
//! | C6 | `verify_floyd_cycle_detection`, `verify_hare_leads` (abstract Floyd invariant) | `verify_find_cycle_is_complete_and_correct`, `_is_sound_for_any_budget`, `verify_find_cycle_zero_budget` (the real `find_cycle`) |
//!
//! C4 has one file (`C4_verify_security_bound.rs`). The C-numbers are those
//! of TODO.md (C5 = side channels).

mod c1_information_loss {
    include!("../../proofs/kani/C1_verify_information_loss_total.rs");
}

mod c2_lyapunov {
    include!("../../proofs/kani/C2_verify_lyapunov_spectrum.rs");
}

mod c3_quantum {
    include!("../../proofs/kani/C3_verify_quantum_reduction.rs");
}

mod c4_keystream {
    include!("../../proofs/kani/C4_verify_security_bound.rs");
}

mod c5_side_channel {
    include!("../../proofs/kani/C5_verify_side_channel.rs");
}

mod c6_periodicity {
    include!("../../proofs/kani/C6_verify_periodicity.rs");
}

mod legacy_information_loss {
    include!("../../proofs/kani/verify_information_loss_total.rs");
}

mod legacy_lyapunov {
    include!("../../proofs/kani/verify_lyapunov_spectrum.rs");
}

mod legacy_periodicity {
    include!("../../proofs/kani/verify_periodicity.rs");
}

mod legacy_side_channel {
    include!("../../proofs/kani/verify_side_channel.rs");
}

mod legacy_c3 {
    include!("../../proofs/kani/verify_c3_quantum_reduction.rs");
}

// Integrated 2026-12-02 (TODO "Cleanup"): the harnesses of these former
// templates that verified and state a real property of the code.
mod acceleration { include!("../../proofs/kani/acceleration_proofs.rs"); }
mod fixed_equivalence { use crate::Fixed; include!("../../proofs/kani/fixed_equivalence.rs"); }
mod integrator { use alloc::vec; use alloc::vec::Vec; include!("../../proofs/kani/integrator_proofs.rs"); }
mod vec3 { include!("../../proofs/kani/vec3_proofs.rs"); }
