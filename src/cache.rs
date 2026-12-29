//! Optional directory index for exact, case-sensitive fixed searches. Record
//! the presence of hashed two-byte fragments, never actual matching text.
//! Any collision merely forces a normal scan. Cache errors are non-fatal.
use crate::{Mode, Options};
use std::{
    collections::HashMap,
    env, fs,
    hash::{DefaultHasher, Hash, Hasher},
    io::Write,
    path::{Path, PathBuf},
    sync::Mutex,
};

#[derive(Default)]
pub struct Index {
    path: Option<PathBuf>,
    required: [u64; 4],
    rows: Mutex<HashMap<u64, [u64; 4]>>,
}
fn hash(x: impl Hash) -> u64 {
    let mut state = DefaultHasher::new();
    x.hash(&mut state);
    state.finish()
}
fn fragments(s: &[u8]) -> [u64; 4] {
    let mut bits = [0; 4];
    for w in s.windows(2) {
        let bit = w[0].wrapping_mul(131) ^ w[1];
        bits[(bit / 64) as usize] |= 1 << (bit % 64);
    }
    bits
}
#[cfg(unix)]
fn key(p: &Path) -> Option<u64> {
    use std::os::unix::fs::MetadataExt;
    let m = p.metadata().ok()?;
    Some(hash((
        m.dev(),
        m.ino(),
        m.size(),
        m.mtime(),
        m.mtime_nsec(),
        m.ctime(),
        m.ctime_nsec(),
    )))
}
#[cfg(not(unix))]
fn key(_: &Path) -> Option<u64> {
    None
}
impl Index {
    pub fn open(o: &Options) -> Self {
        if !cfg!(unix)
            || !o.cache
            || env::var_os("BGREP_NO_CACHE").as_deref() == Some("1".as_ref())
            || !o.regex.fixed
            || o.regex.ignore_case
            || o.regex.smart
            || o.invert
            || o.zip
            || o.passthru
            || o.zero
            || o.stats
            || o.patterns.len() != 1
            || o.patterns[0].len() < 2
            || o.paths.len() > 1
            || !matches!(
                o.mode,
                Mode::Lines | Mode::With | Mode::Count | Mode::Matches
            )
        {
            return Self::default();
        }
        let Some(dir) = env::var_os("BGREP_CACHE_DIR")
            .map(PathBuf::from)
            .or_else(|| env::var_os("XDG_CACHE_HOME").map(|s| PathBuf::from(s).join("bloodbench")))
            .or_else(|| env::var_os("HOME").map(|s| PathBuf::from(s).join(".cache/bloodbench")))
        else {
            return Self::default();
        };
        let root = o
            .paths
            .first()
            .map(PathBuf::as_path)
            .unwrap_or(Path::new("."));
        if !root.is_dir() || dir.is_symlink() || fs::create_dir_all(&dir).is_err() {
            return Self::default();
        }
        let name = hash((root.canonicalize().ok(), &o.encoding));
        let path = dir.join(format!("bgrep-rs-v1-{name:x}"));
        let mut rows = HashMap::new();
        if let Ok(meta) = path.symlink_metadata()
            && meta.is_file()
            && meta.len() < 64 << 20
            && let Ok(b) = fs::read(&path)
        {
            for chunk in b.chunks_exact(48) {
                let mut words = [0u64; 6];
                for (word, raw) in words.iter_mut().zip(chunk.chunks_exact(8)) {
                    *word = u64::from_le_bytes(raw.try_into().unwrap())
                }
                if hash(&words[..5]) == words[5] {
                    rows.insert(words[0], [words[1], words[2], words[3], words[4]]);
                }
            }
        }
        Self {
            path: Some(path),
            required: fragments(o.patterns[0].as_bytes()),
            rows: Mutex::new(rows),
        }
    }
    pub fn probe(&self, path: &Path) -> (bool, Option<u64>) {
        if self.path.is_none() {
            return (false, None);
        }
        let Some(id) = key(path) else {
            return (false, None);
        };
        if let Some(bits) = self.rows.lock().unwrap().get(&id) {
            return (
                bits.iter().zip(self.required).any(|(b, r)| b & r != r),
                None,
            );
        }
        (false, Some(id))
    }
    pub fn learn(&self, id: u64, path: &Path, data: &[u8]) {
        if key(path) == Some(id) {
            let bits = fragments(data);
            self.rows.lock().unwrap().insert(id, bits);
        }
    }
    pub fn save(&self) -> std::io::Result<()> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        let mut tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
        {
            let mut buf = std::io::BufWriter::new(tmp.as_file_mut());
            for (&key, &[a, b, c, d]) in self.rows.lock().unwrap().iter().take(1_000_000) {
                let row = [key, a, b, c, d];
                for n in row.into_iter().chain([hash(&row[..])]) {
                    buf.write_all(&n.to_le_bytes())?
                }
            }
            buf.flush()?;
        }
        tmp.persist(path)?;
        Ok(())
    }
}
