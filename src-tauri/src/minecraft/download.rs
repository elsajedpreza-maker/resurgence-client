use futures_util::{stream, StreamExt};
use sha1::{Digest, Sha1};
use std::path::{Path, PathBuf};

pub struct Job {
    pub url: String,
    pub dest: PathBuf,
    pub sha1: Option<String>,
}

fn es<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// Quick check used before every launch: is this file already present and intact?
/// Known size -> compare sizes (instant). Otherwise fall back to the checksum.
pub fn already_ok(job: &Job, size: Option<u64>) -> bool {
    let Ok(meta) = std::fs::metadata(&job.dest) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    match (size, &job.sha1) {
        (Some(s), _) => meta.len() == s,
        (None, Some(h)) => std::fs::read(&job.dest).map(|b| sha1_hex(&b) == *h).unwrap_or(false),
        (None, None) => true,
    }
}

pub fn sha1_hex(bytes: &[u8]) -> String {
    let mut h = Sha1::new();
    h.update(bytes);
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

async fn is_valid(dest: &Path, sha1: Option<&str>) -> bool {
    match tokio::fs::read(dest).await {
        Ok(bytes) => sha1.map_or(true, |h| sha1_hex(&bytes) == h),
        Err(_) => false,
    }
}

pub async fn fetch(http: &reqwest::Client, url: &str) -> Result<Vec<u8>, String> {
    let resp = http.get(url).send().await.map_err(es)?.error_for_status().map_err(es)?;
    resp.bytes().await.map(|b| b.to_vec()).map_err(es)
}

/// Downloads a file unless a valid copy already exists. Verifies SHA1 and retries.
pub async fn ensure_file(http: &reqwest::Client, job: &Job) -> Result<(), String> {
    if is_valid(&job.dest, job.sha1.as_deref()).await {
        return Ok(());
    }
    if let Some(parent) = job.dest.parent() {
        tokio::fs::create_dir_all(parent).await.map_err(es)?;
    }
    let mut last = String::from("download failed");
    for _ in 0..3 {
        match fetch(http, &job.url).await {
            Ok(bytes) => {
                if let Some(h) = &job.sha1 {
                    if sha1_hex(&bytes) != *h {
                        last = format!("checksum mismatch for {}", job.url);
                        continue;
                    }
                }
                let tmp = job.dest.with_extension("part");
                tokio::fs::write(&tmp, &bytes).await.map_err(es)?;
                tokio::fs::rename(&tmp, &job.dest).await.map_err(es)?;
                return Ok(());
            }
            Err(e) => last = e,
        }
    }
    Err(last)
}

pub async fn download_all(
    http: &reqwest::Client,
    jobs: Vec<Job>,
    on: &(dyn Fn(usize, usize) + Sync),
) -> Result<(), String> {
    let total = jobs.len();
    let mut done = 0;
    let mut results = Box::pin(
        stream::iter(jobs)
            .map(|j| {
                let h = http.clone();
                async move { ensure_file(&h, &j).await }
            })
            .buffer_unordered(16),
    );
    while let Some(r) = results.next().await {
        r?;
        done += 1;
        on(done, total);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn already_ok_checks_size_and_hash() {
        let path = std::env::temp_dir().join(format!("resurgence-dl-{}.bin", std::process::id()));
        std::fs::write(&path, b"abc").unwrap();
        let good = Job { url: String::new(), dest: path.clone(), sha1: Some("a9993e364706816aba3e25717850c26c9cd0d89d".into()) };
        let bad = Job { url: String::new(), dest: path.clone(), sha1: Some("0000000000000000000000000000000000000000".into()) };
        assert!(already_ok(&good, Some(3)));
        assert!(!already_ok(&good, Some(4)));
        assert!(already_ok(&good, None));
        assert!(!already_ok(&bad, None));
        let _ = std::fs::remove_file(&path);
        assert!(!already_ok(&good, Some(3)));
    }

    #[test]
    fn sha1_matches_known_value() {
        assert_eq!(sha1_hex(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
    }
}
