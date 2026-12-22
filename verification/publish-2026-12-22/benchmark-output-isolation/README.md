# Fresh CI benchmark outputs

A successful cache restore repopulated the fixed target output directories in
the next Linux run. Both harnesses correctly refused to overwrite prior evidence.
Reusable CI workflows now choose independent run/attempt paths under RUNNER_TEMP,
which the Rust target cache does not restore. The same artifact patterns are
uploaded from those paths. No harness guard, reference model or acceptance
criterion was weakened.

Two local regression methods exercise both workflows across two attempts and
confirm that both harnesses continue rejecting pre-existing evidence. These
checks validate orchestration only. Fresh Linux physical/control execution is
pending; the recorded failures do not establish new physical passes. Historical
Validation receipts retain their original inputs, dates and binary identities.
