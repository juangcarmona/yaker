//! An append-only file of withdrawals, kept outside the database so that a restore cannot undo them.

use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tokio::{
    fs::{File, OpenOptions},
    io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt},
    sync::Mutex,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Withdrawal {
    pub consumer: String,
    pub domain: String,
    pub source_key: String,
    /// Old generation fences are integers. An exact-only withdrawal has no generation fence.
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub generation: Option<i64>,
    /// Each named revision remains retired even if the backup never recorded it.
    pub revisions: Vec<String>,
    pub withdrawn_at: DateTime<Utc>,
}

pub struct Journal {
    path: PathBuf,
    file: Mutex<File>,
}

impl Journal {
    pub async fn open(path: &Path, create: bool) -> std::io::Result<Self> {
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            tokio::fs::create_dir_all(parent).await?;
        }
        let mut file = OpenOptions::new()
            .create(create)
            .read(true)
            .append(true)
            .open(path)
            .await?;

        // A crash can leave a partial last line; end it so the next entry starts cleanly.
        let len = file.metadata().await?.len();
        if len > 0 {
            file.seek(std::io::SeekFrom::Start(len - 1)).await?;
            let mut last = [0u8; 1];
            file.read_exact(&mut last).await?;
            if last[0] != b'\n' {
                file.write_all(b"\n").await?;
                file.sync_data().await?;
            }
        }

        Ok(Self {
            path: path.to_path_buf(),
            file: Mutex::new(file),
        })
    }

    /// Writes the entry and waits until it is on disk.
    pub async fn append(&self, entry: &Withdrawal) -> std::io::Result<()> {
        let mut line = serde_json::to_vec(entry)?;
        line.push(b'\n');
        let mut file = self.file.lock().await;
        file.write_all(&line).await?;
        file.sync_data().await
    }

    /// Strict replay refuses to start when it cannot account for every entry.
    pub async fn read_all(&self, strict: bool) -> std::io::Result<Vec<Withdrawal>> {
        let _guard = self.file.lock().await;
        let text = tokio::fs::read_to_string(&self.path).await?;
        let mut entries = Vec::new();
        for (number, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            match serde_json::from_str(line) {
                Ok(entry) => entries.push(entry),
                Err(_) if strict => {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!("invalid withdrawal journal entry at line {}", number + 1),
                    ));
                }
                Err(err) => tracing::warn!(
                    line = number + 1,
                    error = %err,
                    "skipping an unreadable withdrawal journal line"
                ),
            }
        }
        Ok(entries)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(key: &str) -> Withdrawal {
        Withdrawal {
            consumer: "support".to_string(),
            domain: "handbook".to_string(),
            source_key: key.to_string(),
            generation: Some(1),
            revisions: vec!["r1".to_string()],
            withdrawn_at: Utc::now(),
        }
    }

    #[tokio::test]
    async fn entries_survive_reopening_and_a_torn_last_line() {
        let dir = std::env::temp_dir().join(format!("yaker-journal-{}", uuid::Uuid::new_v4()));
        let path = dir.join("nested").join("withdrawals.jsonl");

        let journal = Journal::open(&path, true).await.unwrap();
        journal.append(&entry("a.md")).await.unwrap();
        drop(journal);

        let mut raw = OpenOptions::new().append(true).open(&path).await.unwrap();
        raw.write_all(b"{\"consumer\":\"supp").await.unwrap();
        drop(raw);

        let journal = Journal::open(&path, true).await.unwrap();
        journal.append(&entry("b.md")).await.unwrap();
        let keys: Vec<String> = journal
            .read_all(false)
            .await
            .unwrap()
            .into_iter()
            .map(|e| e.source_key)
            .collect();
        assert_eq!(keys, ["a.md", "b.md"]);

        drop(journal);
        let _ = std::fs::remove_dir_all(dir);
    }
}
