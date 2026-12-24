# Threat model: Rattle Booking

A two-slot calendar kernel (`booking/src/lib.rt`) for one resource. Half-open intervals `[start, end)` must never overlap; reservations are cancelled by their original ID. It has no I/O, storage or network code. It is a research prototype.

## In-scope code

- `booking/src/lib.rt`: the Rattle source and its contracts. Main target.
- `check.sh` and `test.rs`: strip contracts, compile with overflow checks and run executable examples.
- `booking/proofs/Lib.antt`, `booking/BUILD.bazel`, `native.sh`: the native AnTT proof wiring.

## Adversarial inputs

- Every command field of `step`: `id`, `kind`, `start`, `end`, `reference`, any u64.
- Any u64 state reachable from seven zeros, and arbitrary (possibly invalid) states, which the kernel must reject.

The host is trusted to pass back the state the kernel returned and to serialize calls. Within that model, an attacker controls every command field.

## Properties that must hold

- Non-overlap: after an accepted step the first interval ends at or before the second starts; each stored interval is non-empty.
- Cancellation removes exactly the named reservation and keeps the other.
- Replay, monotone watermark and atomic rejection; no overflow on any u64 input.

## Out of scope

- Authentication and authorization of callers, roles and agents. Every README makes the host responsible for this; the kernel trusts the values it is given.
- Storage, crash recovery, concurrency and serialization of transitions. The host must serialize calls and commit every returned field atomically; two workers reading stale state can break the global invariants by design.
- Bugs in the upstream Rattle compiler, AnTT, rustc or Z3. Report those upstream (https://github.com/anthropics/rattle). A bug in this repository's own checkers (`proof/*.py`, `check.sh`, `compile.sh`, `tests/mutations.py`) that lets a wrong kernel pass *is* in scope.
- The GitHub workflows that bootstrap the compiler (hours of CPU on hosted runners) and their runtime cost.
- Behaviour the README documents as a limitation, unless the code does something different from the documentation.
- Time-zone conversion, recurring events and more than two entries, which the model excludes.
- A reservation accepted with ID 2^64 − 1 cannot be cancelled afterwards, because no fresh ID remains.

## Severity rubric

- **Critical:** Two accepted reservations that overlap (double booking).
- **High:** Cancelling a reservation other than the one named, or a replayed ID accepted, or a rejected command that changes state. An invalid input state accepted and turned into an overlapping or empty interval. A reachable overflow or panic.
- **Medium:** A free, non-overlapping interval rejected contrary to the README.
- **Low:** Documentation mismatches; gaps in `test.rs` coverage.

## Useful proof-of-concept types

- A Rust assertion added to `test.rs` with a concrete input tuple that breaks a contract or the README.
- For contract-level claims, a counterexample to a postcondition in `booking/src/lib.rt`, ideally confirmed with the native target of `.oss-scanner/Dockerfile`.

Run the suite offline with `docker build -f .oss-scanner/Dockerfile -t oss-rattle-booking . && docker run --rm --network none oss-rattle-booking`.
