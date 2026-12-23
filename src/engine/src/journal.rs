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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SourceRetirement {
    pub consumer: String,
    pub domain: String,
    pub source_key: String,
    pub retired_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    Withdrawal(Withdrawal),
    SourceRetirement(SourceRetirement),
}

// The old reader decodes the entire journal as UTF-8 before parsing any lines.
// This prefix makes it refuse to start even when it would skip unknown JSON.
const SOURCE_RETIREMENT_FRAME: &[u8] = b"\xffyaker:source-retirement-v1 ";

pub struct Journal {
    path: PathBuf,
    writer: Mutex<Writer>,
}

struct Writer {
    file: File,
    append_uncertain: bool,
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
            writer: Mutex::new(Writer {
                file,
                append_uncertain: false,
            }),
        })
    }

    pub async fn append(&self, entry: &Withdrawal) -> std::io::Result<()> {
        self.append_line(serde_json::to_vec(entry)?).await
    }

    pub async fn append_source_retirement(&self, entry: &SourceRetirement) -> std::io::Result<()> {
        let mut line = SOURCE_RETIREMENT_FRAME.to_vec();
        serde_json::to_writer(&mut line, entry)?;
        self.append_line(line).await?;
        // A newly created journal must survive a crash along with its contents.
        #[cfg(unix)]
        {
            for directory in self.path.ancestors().skip(1) {
                let directory = if directory.as_os_str().is_empty() {
                    Path::new(".")
                } else {
                    directory
                };
                File::open(directory).await?.sync_all().await?;
            }
        }
        Ok(())
    }

    async fn append_line(&self, mut line: Vec<u8>) -> std::io::Result<()> {
        line.push(b'\n');
        let mut writer = self.writer.lock().await;
        if writer.append_uncertain {
            return Err(std::io::Error::other(
                "a prior journal append needs recovery",
            ));
        }
        // Cancellation or a failed write may leave a torn frame. Do not append
        // another confirmation to an unverified journal.
        writer.append_uncertain = true;
        writer.file.write_all(&line).await?;
        writer.file.sync_data().await?;
        writer.append_uncertain = false;
        Ok(())
    }

    /// Legacy malformed JSON is tolerated only in permissive replay. Permanent
    /// frames and invalid UTF-8 outside those frames always fail closed.
    pub async fn read_all(&self, strict: bool) -> std::io::Result<Vec<Entry>> {
        let _guard = self.writer.lock().await;
        let bytes = tokio::fs::read(&self.path).await?;
        let mut entries = Vec::new();
        for (number, line) in bytes.split(|byte| *byte == b'\n').enumerate() {
            if let Some(record) = line.strip_prefix(SOURCE_RETIREMENT_FRAME) {
                let entry = serde_json::from_slice(record).map_err(|_| invalid_line(number))?;
                entries.push(Entry::SourceRetirement(entry));
                continue;
            }

            let line = std::str::from_utf8(line).map_err(|_| invalid_line(number))?;
            if line.trim().is_empty() {
                continue;
            }
            match serde_json::from_str(line) {
                Ok(entry) => entries.push(Entry::Withdrawal(entry)),
                Err(_) if strict => return Err(invalid_line(number)),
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

fn invalid_line(number: usize) -> std::io::Error {
    std::io::Error::new(
        std::io::ErrorKind::InvalidData,
        format!("invalid withdrawal journal entry at line {}", number + 1),
    )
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
            .map(|entry| match entry {
                Entry::Withdrawal(entry) => entry.source_key,
                Entry::SourceRetirement(_) => panic!("unexpected source retirement"),
            })
            .collect();
        assert_eq!(keys, ["a.md", "b.md"]);

        drop(journal);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[tokio::test]
    async fn permanent_frames_require_a_compatible_reader_even_in_permissive_mode() {
        let dir = std::env::temp_dir().join(format!("yaker-journal-{}", uuid::Uuid::new_v4()));
        let path = dir.join("withdrawals.jsonl");
        let permanent = SourceRetirement {
            consumer: "support".into(),
            domain: "handbook".into(),
            source_key: "retired".into(),
            retired_at: Utc::now(),
        };
        let journal = Journal::open(&path, true).await.unwrap();
        let exact = entry("older");
        journal.append(&exact).await.unwrap();
        journal.append_source_retirement(&permanent).await.unwrap();
        assert!(tokio::fs::read_to_string(&path).await.is_err());
        assert_eq!(
            journal.read_all(false).await.unwrap(),
            [Entry::Withdrawal(exact), Entry::SourceRetirement(permanent)]
        );
        let mut raw = OpenOptions::new().append(true).open(&path).await.unwrap();
        raw.write_all(SOURCE_RETIREMENT_FRAME).await.unwrap();
        raw.write_all(b"{\"consumer\":").await.unwrap();
        drop(raw);
        drop(journal);

        let journal = Journal::open(&path, false).await.unwrap();
        assert!(journal.read_all(false).await.is_err());
        assert!(journal.read_all(true).await.is_err());
        drop(journal);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
