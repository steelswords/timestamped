# Timestamped

Timestamped is a Rust crate to wrap an artbitrary data point in a timestamp.
Each timestamp records both a Utc-localized timestamp from the `chrono` crate,
which allows serialization, deserialization, and human-readable, resolvable time
representation, as well as a `std::time::Instant`, which is used for internal
time difference comparisons.

There are many edge cases around comparing times, but this crate seeks to
address the majority of concerns while presenting a clean, elegant interface.
Suggestions and contributions are welcome!
