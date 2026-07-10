use dashmap::DashMap;
use std::time::{Duration, Instant};

/// Locks out an (username, ip) pair after too many failed login attempts,
/// so brute-forcing the admin password gets rate-limited automatically.
#[derive(Debug)]
struct LockEntry {
    failures: u32,
    locked_until: Option<Instant>,
}

pub struct LoginLockout {
    entries: DashMap<String, LockEntry>,
    max_attempts: u32,
    lockout_duration: Duration,
}

impl LoginLockout {
    pub fn new(max_attempts: u32, lockout_secs: u64) -> Self {
        Self {
            entries: DashMap::new(),
            max_attempts,
            lockout_duration: Duration::from_secs(lockout_secs),
        }
    }

    fn key(username: &str, ip: &str) -> String {
        format!("{}@{}", username.to_lowercase(), ip)
    }

    /// Returns Ok(()) if allowed, Err(retry_after_secs) if locked.
    pub fn check(&self, username: &str, ip: &str) -> Result<(), u64> {
        let key = Self::key(username, ip);
        if let Some(entry) = self.entries.get(&key) {
            if let Some(until) = entry.locked_until {
                if Instant::now() < until {
                    let secs = until
                        .saturating_duration_since(Instant::now())
                        .as_secs()
                        .max(1);
                    return Err(secs);
                }
            }
        }
        Ok(())
    }

    pub fn record_failure(&self, username: &str, ip: &str) -> Option<u64> {
        let key = Self::key(username, ip);
        let mut entry = self.entries.entry(key).or_insert(LockEntry {
            failures: 0,
            locked_until: None,
        });

        if let Some(until) = entry.locked_until {
            if Instant::now() >= until {
                entry.failures = 0;
                entry.locked_until = None;
            }
        }

        entry.failures += 1;
        if entry.failures >= self.max_attempts {
            entry.locked_until = Some(Instant::now() + self.lockout_duration);
            entry.failures = 0;
            return Some(self.lockout_duration.as_secs());
        }
        None
    }

    pub fn clear(&self, username: &str, ip: &str) {
        self.entries.remove(&Self::key(username, ip));
    }
}
