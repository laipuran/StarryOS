use std::{env, fs::File, io, path::Path, process::Command, time::Duration};

use anyhow::{Context, Result, bail};
use sha2::{Digest, Sha256};
use sqlx::{
    Connection, Row, SqliteConnection,
    sqlite::{SqliteConnectOptions, SqliteRow},
};

use crate::model::Run;

// Decision changes invalidate plans, but only parsing changes require reimport.
pub const RULES: i64 = 3;
const PARSER_VERSION: i64 = 2;

pub fn default_db() -> Result<std::path::PathBuf> {
    let root = env::var_os("XDG_STATE_HOME")
        .filter(|s| !s.is_empty())
        .map(std::path::PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".local/state")))
        .context("请用 --db 指定索引路径")?;
    let git = Command::new("git")
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .output()?;
    if !git.status.success() {
        bail!("请在目标仓库内运行，或用 --db 指定索引路径");
    }
    let id = format!("{:x}", Sha256::digest(git.stdout));
    Ok(root.join("starryos/xtest").join(id).join("results.sqlite3"))
}

pub struct Store(SqliteConnection);

pub(crate) struct HistoricalCell {
    pub name: String,
    pub arch: String,
    pub libc: String,
    pub verified: bool,
}

impl Store {
    pub async fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let options = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true)
            .busy_timeout(Duration::from_secs(10));
        let mut db = SqliteConnection::connect_with(&options).await?;
        sqlx::raw_sql(
            "CREATE TABLE IF NOT EXISTS runs (
                id TEXT PRIMARY KEY, fingerprint TEXT UNIQUE NOT NULL, conflict INTEGER DEFAULT 0
             );
             CREATE TABLE IF NOT EXISTS records (
                id TEXT REFERENCES runs, rules INTEGER, data TEXT NOT NULL,
                PRIMARY KEY(id, rules)
             );
             CREATE TABLE IF NOT EXISTS cases (
                name TEXT, id TEXT REFERENCES runs, PRIMARY KEY(name,id)
             );
             CREATE TABLE IF NOT EXISTS conflicts (
                id TEXT, fingerprint TEXT, directory TEXT, PRIMARY KEY(id,fingerprint)
             );
             CREATE INDEX IF NOT EXISTS record_tree ON records(
                 json_extract(data,'$.tree'), json_extract(data,'$.source_verified'), id, rules
             );
             CREATE INDEX IF NOT EXISTS case_run ON cases(id,name);
             CREATE VIEW IF NOT EXISTS latest_records AS
                 SELECT id, conflict, data, rules FROM runs JOIN records USING(id)
                 WHERE rules=(SELECT max(rules) FROM records r WHERE r.id=runs.id);",
        )
        .execute(&mut db)
        .await?;
        Ok(Self(db))
    }

    pub async fn put(&mut self, run: &Run) -> Result<String> {
        let mut tx = self.0.begin_with("BEGIN IMMEDIATE").await?;
        let row = sqlx::query(
            "SELECT id,fingerprint FROM runs WHERE id=? OR fingerprint=? ORDER BY id=? DESC LIMIT \
             1",
        )
        .bind(&run.id)
        .bind(&run.fingerprint)
        .bind(&run.id)
        .fetch_optional(&mut *tx)
        .await?;
        let id = if let Some(old) = row {
            if old.get::<String, _>("fingerprint") != run.fingerprint {
                sqlx::query("INSERT OR IGNORE INTO conflicts VALUES(?,?,?)")
                    .bind(&run.id)
                    .bind(&run.fingerprint)
                    .bind(&run.directory)
                    .execute(&mut *tx)
                    .await?;
                sqlx::query("UPDATE runs SET conflict=1 WHERE id=?")
                    .bind(&run.id)
                    .execute(&mut *tx)
                    .await?;
                tx.commit().await?;
                bail!("{}: conflicting evidence for run id", run.id);
            }
            old.get::<String, _>("id")
        } else {
            sqlx::query("INSERT INTO runs(id,fingerprint) VALUES(?,?)")
                .bind(&run.id)
                .bind(&run.fingerprint)
                .execute(&mut *tx)
                .await?;
            run.id.clone()
        };
        sqlx::query("INSERT OR REPLACE INTO records VALUES(?,?,?)")
            .bind(&id)
            .bind(PARSER_VERSION)
            .bind(serde_json::to_string(run)?)
            .execute(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM cases WHERE id=?")
            .bind(&id)
            .execute(&mut *tx)
            .await?;
        sqlx::query(
            "INSERT OR IGNORE INTO cases SELECT json_extract(value,'$.name'), records.id
                     FROM records, json_each(data, '$.attempts') WHERE records.id=? AND rules=?",
        )
        .bind(&id)
        .bind(PARSER_VERSION)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(id)
    }

    pub async fn read(&mut self, id: Option<&str>, name: Option<&str>) -> Result<Vec<Run>> {
        let mut query = sqlx::QueryBuilder::new("SELECT * FROM latest_records WHERE 1");
        if let Some(id) = id {
            query.push(" AND id=").push_bind(id);
        }
        if let Some(name) = name {
            query
                .push(" AND id IN (SELECT id FROM cases WHERE name=")
                .push_bind(name)
                .push(")");
        }
        decode(
            query
                .push(" ORDER BY id")
                .build()
                .fetch_all(&mut self.0)
                .await?,
            None,
        )
    }

    pub async fn named(&mut self, names: &[String]) -> Result<Vec<Run>> {
        self.named_rows(names, None).await
    }

    pub(crate) async fn named_for(&mut self, names: &[String], tree: &str) -> Result<Vec<Run>> {
        self.named_rows(names, Some(tree)).await
    }

    async fn named_rows(
        &mut self,
        names: &[String],
        verify_tree: Option<&str>,
    ) -> Result<Vec<Run>> {
        let rows = sqlx::query(
            "SELECT * FROM latest_records WHERE id IN (
                SELECT id FROM cases WHERE name IN (SELECT value FROM json_each(?))
             ) ORDER BY id",
        )
        .bind(serde_json::to_string(names)?)
        .fetch_all(&mut self.0)
        .await?;
        decode(rows, verify_tree)
    }

    pub(crate) async fn for_tree(&mut self, tree: &str) -> Result<Vec<Run>> {
        let rows = sqlx::query(
            "SELECT * FROM latest_records WHERE json_extract(data,'$.tree')=? ORDER BY id",
        )
        .bind(tree)
        .fetch_all(&mut self.0)
        .await?;
        decode(rows, Some(tree))
    }

    pub(crate) async fn for_trees(&mut self, trees: &[&str]) -> Result<Vec<Run>> {
        let rows = sqlx::query(
            "SELECT * FROM latest_records
             WHERE json_extract(data,'$.tree') IN (SELECT value FROM json_each(?))
               AND json_extract(data,'$.source_verified')=1 ORDER BY id",
        )
        .bind(serde_json::to_string(trees)?)
        .fetch_all(&mut self.0)
        .await?;
        decode(rows, None)
    }

    // Status JSON includes off-tree history as stale evidence. Only target
    // tree files can gate admission, so leave other originals unchecked.
    pub(crate) async fn read_scoped(&mut self, target_tree: &str) -> Result<Vec<Run>> {
        let rows = sqlx::query("SELECT * FROM latest_records ORDER BY id")
            .fetch_all(&mut self.0)
            .await?;
        decode(rows, Some(target_tree))
    }

    // A candidate must have verified target observations. Include all other
    // runs for those names too: their history is part of the JSON response.
    pub(crate) async fn candidates(&mut self, tree: &str) -> Result<Vec<Run>> {
        let rows = sqlx::query(
            "SELECT * FROM latest_records WHERE id IN (
                SELECT id FROM cases WHERE name IN (
                    SELECT name FROM cases JOIN latest_records USING(id)
                    WHERE json_extract(data,'$.tree')=? AND \
             json_extract(data,'$.source_verified')=1
                )
             ) ORDER BY id",
        )
        .bind(tree)
        .fetch_all(&mut self.0)
        .await?;
        decode(rows, Some(tree))
    }

    pub(crate) async fn brief(&mut self, tree: &str) -> Result<(Vec<Run>, Vec<HistoricalCell>)> {
        let mut tx = self.0.begin().await?;
        let rows = sqlx::query(
            "SELECT * FROM latest_records WHERE json_extract(data,'$.tree')=? ORDER BY id",
        )
        .bind(tree)
        .fetch_all(&mut *tx)
        .await?;
        // Text renders only the source gap for off-tree observations. Keep
        // even NULL trees and never use these cells as admission evidence.
        let historical = sqlx::query(
            "WITH sources AS MATERIALIZED (
                 SELECT id, coalesce(json_extract(data,'$.source_verified'),0) AS verified
                 FROM latest_records WHERE json_extract(data,'$.tree') IS NOT ?
             )
             SELECT DISTINCT json_extract(a.value,'$.name') AS name,
                json_extract(a.value,'$.arch') AS arch, json_extract(a.value,'$.libc') AS libc,
                verified
             FROM sources JOIN latest_records USING(id), json_each(data,'$.attempts') a",
        )
        .bind(tree)
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        let cells = historical
            .into_iter()
            .map(|row| HistoricalCell {
                name: row.get("name"),
                arch: row.get("arch"),
                libc: row.get("libc"),
                verified: row.get("verified"),
            })
            .collect();
        Ok((decode(rows, Some(tree))?, cells))
    }
}

// `verify_tree` limits original-file digests to the runs that can affect the
// query's decision. Identity errors (conflict/reimport) always stay attached
// so historical observations retain their citations.
fn decode(rows: Vec<SqliteRow>, verify_tree: Option<&str>) -> Result<Vec<Run>> {
    let mut runs = Vec::new();
    for row in rows {
        let mut run: Run = serde_json::from_str(row.get("data"))?;
        run.id = row.get("id");
        if row.get::<bool, _>("conflict") {
            run.errors.push("conflicting_run_id".into());
        }
        if row.get::<i64, _>("rules") != PARSER_VERSION {
            run.errors.push("reimport_required".into());
        }
        if verify_tree.is_none_or(|tree| run.tree.as_deref() == Some(tree)) {
            for (file, expected) in &run.files {
                if let Err(error) = verify(Path::new(&run.directory), file, expected) {
                    run.errors.push(format!("unverifiable: {file}: {error}"));
                }
            }
        }
        runs.push(run);
    }
    Ok(runs)
}

fn verify(root: &Path, name: &str, expected: &str) -> Result<()> {
    let path = root.join(name).canonicalize().context("missing original")?;
    if !path.starts_with(root) || !path.is_file() {
        bail!("invalid original path");
    }
    let mut digest = Sha256::new();
    io::copy(&mut File::open(path)?, &mut digest)?;
    if format!("{:x}", digest.finalize()) != expected {
        bail!("digest mismatch");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::model::Attempt;

    #[test]
    fn old_assertion_rules_require_reimport_without_duplicating_runs() -> Result<()> {
        tokio::runtime::Builder::new_current_thread()
            .build()?
            .block_on(async {
                let dir = tempfile::tempdir()?;
                let mut db = Store::open(&dir.path().join("index")).await?;
                let run = Run {
                    id: "old".into(),
                    fingerprint: "same-originals".into(),
                    ..Default::default()
                };
                db.put(&run).await?;
                sqlx::query("UPDATE records SET rules=1")
                    .execute(&mut db.0)
                    .await?;
                assert_eq!(db.read(None, None).await?[0].errors, ["reimport_required"]);
                db.put(&run).await?;
                let results = db.read(None, None).await?;
                assert_eq!(results.len(), 1);
                assert!(results[0].errors.is_empty());
                Ok(())
            })
    }

    #[test]
    fn reimport_relocates_and_conflict_blocks_original() -> Result<()> {
        tokio::runtime::Builder::new_current_thread()
            .build()?
            .block_on(async {
                let dir = tempfile::tempdir()?;
                let mut db = Store::open(&dir.path().join("index")).await?;
                let mut run = Run {
                    id: "first".into(),
                    fingerprint: "abc".into(),
                    attempts: vec![Attempt {
                        name: "read01".into(),
                        ..Default::default()
                    }],
                    ..Default::default()
                };
                db.put(&run).await?;
                run.directory = dir.path().canonicalize()?.display().to_string();
                run.id = "copy".into();
                assert_eq!(db.put(&run).await?, "first");
                let results = db.read(None, Some("read01")).await?;
                assert_eq!(results.len(), 1);
                assert_eq!(results[0].directory, run.directory);
                run.id = "first".into();
                run.fingerprint = "def".into();
                assert!(db.put(&run).await.is_err());
                assert_eq!(
                    db.read(Some("first"), None).await?[0].errors,
                    ["conflicting_run_id"]
                );
                Ok(())
            })
    }

    #[test]
    fn legacy_schema_without_view_still_opens_and_reports_identity() -> Result<()> {
        let runtime = tokio::runtime::Builder::new_current_thread().build()?;
        runtime.block_on(async {
            let dir = tempfile::tempdir()?;
            let path = dir.path().join("legacy.db");
            let mut legacy = SqliteConnection::connect_with(
                &SqliteConnectOptions::new()
                    .filename(&path)
                    .create_if_missing(true),
            )
            .await?;
            sqlx::raw_sql(
                "CREATE TABLE runs (
                    id TEXT PRIMARY KEY, fingerprint TEXT UNIQUE NOT NULL, conflict INTEGER \
                 DEFAULT 0
                 );
                 CREATE TABLE records (
                    id TEXT REFERENCES runs, rules INTEGER, data TEXT NOT NULL,
                    PRIMARY KEY(id, rules)
                 );
                 CREATE TABLE cases (
                    name TEXT, id TEXT REFERENCES runs, PRIMARY KEY(name,id)
                 );
                 CREATE TABLE conflicts (
                    id TEXT, fingerprint TEXT, directory TEXT, PRIMARY KEY(id,fingerprint)
                 );",
            )
            .execute(&mut legacy)
            .await?;
            let run = Run {
                id: "old".into(),
                fingerprint: "legacy".into(),
                tree: Some("tree".into()),
                source_verified: true,
                attempts: vec![Attempt {
                    name: "read01".into(),
                    ..Default::default()
                }],
                ..Default::default()
            };
            sqlx::query("INSERT INTO runs(id,fingerprint,conflict) VALUES(?,?,1)")
                .bind(&run.id)
                .bind(&run.fingerprint)
                .execute(&mut legacy)
                .await?;
            sqlx::query("INSERT INTO records VALUES(?,?,?)")
                .bind(&run.id)
                .bind(PARSER_VERSION)
                .bind(serde_json::to_string(&run)?)
                .execute(&mut legacy)
                .await?;
            sqlx::query("INSERT INTO cases VALUES('read01','old')")
                .execute(&mut legacy)
                .await?;
            legacy.close().await?;

            let mut db = Store::open(&path).await?;
            let runs = db.read_scoped("tree").await?;
            assert_eq!(runs.len(), 1);
            assert_eq!(runs[0].errors, ["conflicting_run_id"]);
            assert_eq!(db.named(&["read01".to_string()]).await?.len(), 1);
            assert_eq!(db.brief("tree").await?.0.len(), 1);
            Ok(())
        })
    }

    #[test]
    fn scoped_queries_verify_originals_only_for_target_tree() -> Result<()> {
        tokio::runtime::Builder::new_current_thread()
            .build()?
            .block_on(async {
                let dir = tempfile::tempdir()?;
                let root = dir.path().canonicalize()?;
                for name in ["target", "missing", "off", "legacy"] {
                    std::fs::create_dir(root.join(name))?;
                }
                let mut db = Store::open(&dir.path().join("index")).await?;
                let digest = format!("{:x}", Sha256::digest(b"ok"));
                std::fs::write(root.join("target/rv.log"), b"ok")?;
                let attempt = || Attempt {
                    arch: "rv".into(),
                    libc: "musl".into(),
                    name: "case01".into(),
                    ordinal: 1,
                    ..Default::default()
                };
                let make = |id: &str, subdir: &str, tree: &str, verified: bool, file: &str| Run {
                    id: id.into(),
                    fingerprint: id.into(),
                    directory: root.join(subdir).display().to_string(),
                    tree: Some(tree.into()),
                    source_verified: verified,
                    attempts: vec![attempt()],
                    files: BTreeMap::from([(file.into(), digest.clone())]),
                    ..Default::default()
                };
                let target = make("target", "target", "t", true, "rv.log");
                let missing = make("missing", "missing", "t", true, "rv.log");
                let off = make("off", "off", "other", true, "off.log");
                let legacy = Run {
                    files: BTreeMap::new(),
                    ..make("legacy", "legacy", "t", false, "rv.log")
                };
                for run in [&target, &missing, &off, &legacy] {
                    db.put(run).await?;
                }

                let scoped = db.read_scoped("t").await?;
                let by_id = |runs: &[Run], id: &str| {
                    runs.iter().find(|r| r.id == id).unwrap().errors.clone()
                };
                assert!(by_id(&scoped, "target").is_empty());
                assert_eq!(
                    by_id(&scoped, "missing"),
                    ["unverifiable: rv.log: missing original"]
                );
                assert!(by_id(&scoped, "off").is_empty());
                assert!(
                    !by_id(&scoped, "legacy")
                        .iter()
                        .any(|e| e.contains("unverifiable"))
                );

                let named = db.named_for(&["case01".to_string()], "t").await?;
                assert!(by_id(&named, "off").is_empty());
                assert!(!by_id(&named, "missing").is_empty());
                let all = db.named(&["case01".to_string()]).await?;
                assert_eq!(
                    by_id(&all, "off"),
                    ["unverifiable: off.log: missing original"]
                );
                let other = db.read_scoped("other").await?;
                assert!(by_id(&other, "target").is_empty());
                assert_eq!(
                    by_id(&other, "off"),
                    ["unverifiable: off.log: missing original"]
                );

                let tree = db.for_tree("t").await?;
                assert_eq!(tree.len(), 3);
                assert!(tree.iter().any(|r| r.id == "legacy"));
                let verified = db.for_trees(&["t"]).await?;
                assert_eq!(verified.len(), 2);
                assert!(!verified.iter().any(|r| r.id == "legacy"));
                Ok(())
            })
    }
}
