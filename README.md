# Rattle Booking

[All Rattle projects](https://github.com/asdat/awesome-rattle) · [Native checks](https://github.com/asdat/rattle-booking/actions/workflows/native.yml) · [Apache 2.0](LICENSE)

A [two-entry calendar](booking/src/lib.rt) for one resource. Intervals include their start and exclude their end. Two bookings can meet at noon. They cannot both own the minute before noon.

## Try a schedule

The seven state fields hold two chronological (start, end, reservation ID) triples and the last accepted command ID. Begin with seven zeros. Pass those fields to step followed by the five command fields below. The final output field is acceptance (1 or 0).

| ID · operation · start · end · reference | Result | Schedule |
| --- | --- | --- |
| 1 1 12 14 0 | Book | [12,14) |
| 2 1 11 13 0 | Reject overlap | [12,14) |
| 3 1 10 12 0 | Book before first | [10,12) [12,14) |
| 4 2 0 0 1 | Cancel by ID | [10,12) |

Time is expressed in consistent integer ticks. Operation 1 requires an empty slot and a nonempty interval. Operation 2 cancels the exact reservation by its original ID. Rejection preserves the state. Accepted command IDs must increase.

## Check the model

Run `./check.sh` with Rust 1.92 to exercise 6,655 interval pairs, cancellations, invalid states and boundaries. It strips annotations. To verify the original Rattle contracts use [setup-rattle](https://github.com/asdat/setup-rattle), Bazelisk as bazel and `./native.sh`. See [test cases](test.rs).

The non-overlap contract applies to accepted transitions. The caller must serialize requests and commit state atomically. The model excludes concurrent storage, identity, time-zone conversion and recurring events.
