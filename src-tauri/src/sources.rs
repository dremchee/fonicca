//! Register whole folders and selections of individual files in the same index.
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use rusqlite::{Connection, TransactionBehavior, params};

use crate::{audio, error::Result};

#[derive(Default)]
pub struct Input {
    folders: BTreeSet<PathBuf>,
    files: BTreeMap<PathBuf, Vec<PathBuf>>,
    pub skipped: usize,
}

impl Input {
    pub fn classify(paths: Vec<PathBuf>) -> Self {
        let mut input = Self::default();
        for path in paths.into_iter().collect::<BTreeSet<_>>() {
            if path.is_absolute() && path.is_dir() {
                input.folders.insert(path);
            } else if path.is_absolute()
                && path.is_file()
                && audio::is_audio_file(&path)
                && !path
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("._")
            {
                input
                    .files
                    .entry(path.parent().unwrap().to_owned())
                    .or_default()
                    .push(path);
            } else {
                input.skipped += 1;
            }
        }
        input
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Root {
    pub id: i64,
    pub path: PathBuf,
    pub selected_only: bool,
}

pub fn roots(conn: &Connection) -> Result<Vec<Root>> {
    let mut stmt = conn.prepare(
        "SELECT id, path, EXISTS(SELECT 1 FROM source_files WHERE source_id = sources.id) FROM sources",
    )?;
    Ok(stmt
        .query_map([], |r| {
            Ok(Root {
                id: r.get(0)?,
                path: PathBuf::from(r.get::<_, String>(1)?),
                selected_only: r.get(2)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?)
}

fn containing<'a>(roots: &'a [Root], folder: &Path) -> Option<&'a Root> {
    roots
        .iter()
        .filter(|root| {
            if root.selected_only {
                folder == root.path
            } else {
                folder.starts_with(&root.path)
            }
        })
        .max_by_key(|root| root.path.as_os_str().len())
}

pub struct Registration {
    pub scan: BTreeMap<i64, Root>,
    pub removed: Vec<i64>,
}

pub fn register(conn: &mut Connection, input: Input) -> Result<Registration> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let mut roots = roots(&tx)?;
    let mut scan = BTreeMap::new();
    let mut removed = Vec::new();

    // Parents sort before descendants. A folder takes precedence over any
    // individual files in it, regardless of the order supplied by the OS.
    for folder in input.folders {
        if let Some(root) = containing(&roots, &folder).filter(|r| !r.selected_only) {
            scan.insert(root.id, root.clone());
            continue;
        }
        let id = match roots.iter().find(|r| r.path == folder) {
            Some(root) => {
                tx.execute("DELETE FROM source_files WHERE source_id = ?", [root.id])?;
                root.id
            }
            None => insert(&tx, &folder)?,
        };
        let root = Root {
            id,
            path: folder.clone(),
            selected_only: false,
        };
        // Promote selections in subfolders without losing IDs, tags or hidden files.
        for old in roots
            .iter()
            .filter(|r| r.selected_only && r.path.starts_with(&folder) && r.id != root.id)
        {
            tx.execute(
                "UPDATE samples SET source_id = ?1 WHERE source_id = ?2",
                [root.id, old.id],
            )?;
            tx.execute(
                "UPDATE hidden SET source_id = ?1 WHERE source_id = ?2",
                [root.id, old.id],
            )?;
            tx.execute("DELETE FROM sources WHERE id = ?", [old.id])?;
            removed.push(old.id);
        }
        roots.retain(|r| !r.selected_only || !r.path.starts_with(&folder));
        roots.push(root.clone());
        scan.insert(root.id, root);
    }

    for (folder, files) in input.files {
        let root = match containing(&roots, &folder) {
            Some(root) => root.clone(),
            None => Root {
                id: insert(&tx, &folder)?,
                path: folder,
                selected_only: true,
            },
        };
        if root.selected_only {
            select_files(&tx, root.id, &files)?;
        }
        scan.insert(root.id, root);
    }
    tx.commit()?;
    Ok(Registration { scan, removed })
}

fn insert(conn: &Connection, folder: &Path) -> Result<i64> {
    conn.execute(
        "INSERT INTO sources(path, added_at) VALUES (?, unixepoch())",
        [folder.to_string_lossy()],
    )?;
    Ok(conn.last_insert_rowid())
}

fn select_files(conn: &Connection, id: i64, files: &[PathBuf]) -> Result<()> {
    let mut stmt =
        conn.prepare("INSERT OR IGNORE INTO source_files(source_id, path) VALUES (?, ?)")?;
    for file in files {
        stmt.execute(params![id, file.to_string_lossy()])?;
    }
    Ok(())
}

// Generated audio normally registers its output folder. If the user selected
// only specific tracks there, add the outputs without widening that selection.
pub fn register_outputs(db_path: &Path, folder: &Path, paths: &[PathBuf]) -> Result<Root> {
    let mut conn = crate::db::open(db_path)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let root = match containing(&roots(&tx)?, folder) {
        Some(root) => {
            if root.selected_only {
                select_files(&tx, root.id, paths)?;
            }
            root.clone()
        }
        None => Root {
            id: insert(&tx, folder)?,
            path: folder.to_owned(),
            selected_only: false,
        },
    };
    tx.commit()?;
    Ok(root)
}

pub fn source_for_path(conn: &Connection, path: &Path) -> Result<Option<i64>> {
    let Some(root) = roots(conn)?
        .into_iter()
        .filter(|root| path.starts_with(&root.path))
        .max_by_key(|root| root.path.as_os_str().len())
    else {
        return Ok(None);
    };
    if root.selected_only
        && !conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM source_files WHERE source_id = ? AND path = ?)",
            params![root.id, path.to_string_lossy()],
            |r| r.get::<_, bool>(0),
        )?
    {
        return Ok(None);
    }
    Ok(Some(root.id))
}
