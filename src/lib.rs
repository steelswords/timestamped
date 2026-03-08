use chrono::{DateTime, Utc};

pub struct Timestamped<T> {
    monotonic_timestamp: std::time::Instant,
    timestamp: DateTime<Utc>,
    pub data: T,
}

impl<T> Timestamped<T> {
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

    pub fn timestamp(&self) -> DateTime<Utc> {
        self.timestamp
    }
}
