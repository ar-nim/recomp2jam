Synthetic fixture crate for the mutation-helper script tests.

test_mutate_helper.py copies this tree into a temporary git repository and
materializes src/lib.rs from src/lib.rs.in, so no tracked `.rs` file enters
the workspace or the crate-diff checks.

No game data, exe evidence, or production behavior lives here.
