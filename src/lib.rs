use chrono::{DateTime, Utc};
use std::{
    fmt::{Debug, Display},
    ops::{Deref, DerefMut},
};

/// A wrapper struct that records a timestamp for whatever data you give it. The
/// timestamp is recorded using both the system clock (via `chrono`) and a
/// monotonic clock (via `std::time::Instant`).
///
/// The monotonic timestamp is used for all comparisons of timestamps provided
/// by this crate, while the system clock timestamp is used for display,
/// serialization, etc.
pub struct Timestamped<T> {
    /// The monotonic timestamp for this instance. This is used for all comparisons
    /// of timestamps.
    monotonic_timestamp: std::time::Instant,

    /// The system clock timestamp for this instance.
    timestamp: DateTime<Utc>,

    /// The data that is timestamped. This can be any type.
    pub data: T,
}

impl<T> Timestamped<T> {
    /// Creates a new `Timestamped` instance with the given data and the current timestamp.
    pub fn new(datum: T) -> Self {
        // Grab these first so we can get the most accurate timestamp possible.
        let monotonic_timestamp = std::time::Instant::now();
        let chrono_timestamp = Utc::now();
        Self {
            data: datum,
            monotonic_timestamp,
            timestamp: chrono_timestamp,
        }
    }

    /// Updates the timestamp to the current time. Does not modify the underlying data.
    /// (Mnemonic: Like the Unix `touch` command, which updates the timestamp of a file.)
    pub fn touch(&mut self) {
        self.monotonic_timestamp = std::time::Instant::now();
        self.timestamp = Utc::now();
    }

    /// Returns the [`chrono::DateTime`] timestamp for this instance.
    pub fn timestamp(&self) -> DateTime<Utc> {
        self.timestamp
    }

    /// Returns the monotonic timestamp for this instance.
    pub fn monotonic_timestamp(&self) -> std::time::Instant {
        self.monotonic_timestamp
    }
}

impl<T> Default for Timestamped<T>
where
    T: Default,
{
    fn default() -> Self {
        Self::new(T::default())
    }
}

impl<T> Debug for Timestamped<T>
where
    T: Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Timestamped")
            .field("timestamp", &self.timestamp)
            .field("monotonic_timestamp", &self.monotonic_timestamp)
            .field("data", &self.data)
            .finish()
    }
}

impl<T> Display for Timestamped<T>
where
    T: Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Timestamped {{ timestamp: {}, monotonic_timestamp: {:?}, data: {} }}",
            self.timestamp, self.monotonic_timestamp, self.data
        )
    }
}

impl<T> Clone for Timestamped<T>
where
    T: Clone,
{
    fn clone(&self) -> Self {
        Self {
            data: self.data.clone(),
            timestamp: self.timestamp,
            monotonic_timestamp: self.monotonic_timestamp,
        }
    }
}

impl<T> Copy for Timestamped<T> where T: Copy {}

impl<T> PartialEq for Timestamped<T>
where
    T: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.data == other.data && self.monotonic_timestamp == other.monotonic_timestamp
    }
}

impl<T> Deref for Timestamped<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.data
    }
}

impl<T> AsRef<T> for Timestamped<T> {
    fn as_ref(&self) -> &T {
        &self.data
    }
}

impl<T> From<T> for Timestamped<T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

impl<T> DerefMut for Timestamped<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.data
    }
}

impl<T> AsMut<T> for Timestamped<T> {
    fn as_mut(&mut self) -> &mut T {
        &mut self.data
    }
}
