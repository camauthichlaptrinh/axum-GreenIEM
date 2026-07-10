use dashmap::DashMap;
use rand::Rng;
use sha2::{Digest, Sha256};
use std::time::{Duration as StdDuration, Instant};
use uuid::Uuid;

/// Anti-DDoS: tracks request bursts per IP and, once a threshold is
/// exceeded, forces that IP to solve a simple self-hosted math captcha
/// before it can keep hitting sensitive public routes. Normal traffic
/// never sees the captcha.
#[derive(Debug, Clone)]
pub struct CaptchaChallenge {
    pub id: String,
    pub question: String,
    pub answer_hash: String,
    pub expires_at: Instant,
}

struct BurstWindow {
    timestamps: Vec<Instant>,
    challenged_until: Option<Instant>,
}

pub struct BurstCaptcha {
    bursts: DashMap<String, BurstWindow>,
    challenges: DashMap<String, CaptchaChallenge>,
    limit: u32,
    window: StdDuration,
    challenge_duration: StdDuration,
    captcha_ttl: StdDuration,
}

impl BurstCaptcha {
    pub fn new(limit: u32, window_secs: u64, captcha_ttl_secs: u64) -> Self {
        Self {
            bursts: DashMap::new(),
            challenges: DashMap::new(),
            limit,
            window: StdDuration::from_secs(window_secs),
            challenge_duration: StdDuration::from_secs(window_secs * 2),
            captcha_ttl: StdDuration::from_secs(captcha_ttl_secs),
        }
    }

    pub fn record_and_maybe_challenge(&self, ip: &str) {
        let now = Instant::now();
        let mut entry = self.bursts.entry(ip.to_string()).or_insert(BurstWindow {
            timestamps: Vec::new(),
            challenged_until: None,
        });

        entry
            .timestamps
            .retain(|t| now.duration_since(*t) < self.window);
        entry.timestamps.push(now);

        if entry.timestamps.len() as u32 > self.limit {
            entry.challenged_until = Some(now + self.challenge_duration);
        }
    }

    pub fn is_challenged(&self, ip: &str) -> bool {
        if let Some(entry) = self.bursts.get(ip) {
            if let Some(until) = entry.challenged_until {
                return Instant::now() < until;
            }
        }
        false
    }

    pub fn clear_challenge(&self, ip: &str) {
        if let Some(mut entry) = self.bursts.get_mut(ip) {
            entry.challenged_until = None;
            entry.timestamps.clear();
        }
    }

    pub fn create_challenge(&self) -> CaptchaChallenge {
        let mut rng = rand::thread_rng();
        let a: u32 = rng.gen_range(1..20);
        let b: u32 = rng.gen_range(1..20);
        let answer = a + b;
        let id = Uuid::new_v4().to_string();
        let answer_hash = hash_answer(&id, answer);
        let challenge = CaptchaChallenge {
            id: id.clone(),
            question: format!("{a} + {b} = ?"),
            answer_hash,
            expires_at: Instant::now() + self.captcha_ttl,
        };
        self.challenges.insert(id, challenge.clone());
        challenge
    }

    pub fn verify_challenge(&self, id: &str, answer: u32) -> bool {
        let Some((_, challenge)) = self.challenges.remove(id) else {
            return false;
        };
        if Instant::now() > challenge.expires_at {
            return false;
        }
        hash_answer(id, answer) == challenge.answer_hash
    }
}

fn hash_answer(id: &str, answer: u32) -> String {
    let mut hasher = Sha256::new();
    hasher.update(id.as_bytes());
    hasher.update(b":");
    hasher.update(answer.to_string().as_bytes());
    hex::encode(hasher.finalize())
}
