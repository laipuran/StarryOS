use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Barrier},
    time::Duration,
};

use anyhow::Result;
use sqlx::{Connection, Row, SqliteConnection, sqlite::SqliteConnectOptions};
use tempfile::tempdir;
use xtest::{import, model::Run, store::Store};

fn write_run(root: &Path, dir: &str, id: &str, result: &str) -> Result<Run> {
    let path = root.join(dir);
    fs::create_dir_all(&path)?;
    fs::write(
        path.join("manifest.json"),
        format!(r#"{{"run_id":"{id}"}}"#),
    )?;
    fs::write(
        path.join("results.csv"),
        "arch,selector,status,return_code,duration_s,log\r\nrv,ltp-batch:musl:case01,finished,0,1,\
         rv.log\r\n",
    )?;
    fs::write(
        path.join("rv.log"),
        format!(
            "#### Running filtered LTP case /musl/case01 ####\nRUN LTP CASE case01\ntst_test.c:1: \
             TPASS: {result}\nEND LTP CASE case01 : 0\n"
        ),
    )?;
    import::load(&path)
}

fn parallel_put(path: PathBuf, runs: Vec<Run>) -> Vec<Result<String>> {
    let start = Arc::new(Barrier::new(runs.len()));
    let opened = Arc::new(Barrier::new(runs.len()));
    let handles = runs
        .into_iter()
        .map(|run| {
            let path = path.clone();
            let start = Arc::clone(&start);
            let opened = Arc::clone(&opened);
            std::thread::spawn(move || -> Result<String> {
                let runtime = tokio::runtime::Builder::new_current_thread().build()?;
                runtime.block_on(async move {
                    start.wait();
                    let store = Store::open(&path).await;
                    opened.wait();
                    let mut store = store?;
                    store.put(&run).await
                })
            })
        })
        .collect::<Vec<_>>();
    handles
        .into_iter()
        .map(|handle| handle.join().expect("store worker panicked"))
        .collect()
}

async fn raw(path: &Path) -> Result<SqliteConnection> {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true)
        .busy_timeout(Duration::from_secs(10));
    Ok(SqliteConnection::connect_with(&options).await?)
}

async fn count(conn: &mut SqliteConnection, table: &str) -> Result<i64> {
    let row = sqlx::query(&format!("SELECT count(*) AS n FROM {table}"))
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.get("n"))
}

#[test]
fn concurrent_connections_import_same_run_once() -> Result<()> {
    tokio::runtime::Builder::new_current_thread()
        .build()?
        .block_on(async {
            let dir = tempdir()?;
            let root = dir.path().canonicalize()?;
            let path = root.join("index");
            let runs = (0..8)
                .map(|i| write_run(&root, &format!("copy-{i}"), "same", "ok"))
                .collect::<Result<Vec<_>>>()?;
            assert!(runs.iter().all(|r| r.id == "same"));
            assert!(runs.iter().all(|r| r.fingerprint == runs[0].fingerprint));

            let results = parallel_put(path.clone(), runs);
            assert!(
                results.iter().all(Result::is_ok),
                "same run imports failed: {results:?}"
            );
            assert!(results.iter().all(|r| r.as_ref().unwrap() == "same"));

            let mut conn = raw(&path).await?;
            assert_eq!(count(&mut conn, "runs").await?, 1);
            assert_eq!(count(&mut conn, "records").await?, 1);
            assert_eq!(count(&mut conn, "cases").await?, 1);
            assert_eq!(count(&mut conn, "conflicts").await?, 0);
            conn.close().await?;

            let mut store = Store::open(&path).await?;
            let stored = store.read(Some("same"), None).await?;
            assert_eq!(stored.len(), 1);
            assert!(stored[0].errors.is_empty());
            assert_eq!(stored[0].attempts.len(), 1);
            assert_eq!(stored[0].attempts[0].name, "case01");
            Ok(())
        })
}

#[test]
fn concurrent_connections_import_distinct_runs() -> Result<()> {
    tokio::runtime::Builder::new_current_thread()
        .build()?
        .block_on(async {
            let dir = tempdir()?;
            let root = dir.path().canonicalize()?;
            let path = root.join("index");
            let runs = (0..8)
                .map(|i| {
                    write_run(
                        &root,
                        &format!("run-{i}"),
                        &format!("id-{i}"),
                        &i.to_string(),
                    )
                })
                .collect::<Result<Vec<_>>>()?;
            let mut ids = runs
                .iter()
                .map(|r| r.id.clone())
                .collect::<std::collections::BTreeSet<_>>();
            assert_eq!(ids.len(), runs.len());

            let results = parallel_put(path.clone(), runs);
            assert!(
                results.iter().all(Result::is_ok),
                "distinct run imports failed: {results:?}"
            );
            for (i, result) in results.iter().enumerate() {
                assert_eq!(result.as_ref().unwrap(), &format!("id-{i}"));
            }

            let mut conn = raw(&path).await?;
            assert_eq!(count(&mut conn, "runs").await?, 8);
            assert_eq!(count(&mut conn, "records").await?, 8);
            assert_eq!(count(&mut conn, "cases").await?, 8);
            assert_eq!(count(&mut conn, "conflicts").await?, 0);
            conn.close().await?;

            let mut store = Store::open(&path).await?;
            let stored = store.read(None, None).await?;
            assert_eq!(stored.len(), 8);
            for run in stored {
                assert!(run.errors.is_empty(), "{}: {:?}", run.id, run.errors);
                assert_eq!(run.attempts.len(), 1);
                assert_eq!(run.attempts[0].name, "case01");
                ids.remove(&run.id);
            }
            assert!(ids.is_empty());
            Ok(())
        })
}

#[test]
fn concurrent_connections_isolate_same_id_conflicts() -> Result<()> {
    tokio::runtime::Builder::new_current_thread()
        .build()?
        .block_on(async {
            let dir = tempdir()?;
            let root = dir.path().canonicalize()?;
            let path = root.join("index");
            let runs = (0..6)
                .map(|i| {
                    write_run(
                        &root,
                        &format!("conflict-{i}"),
                        "shared",
                        &format!("body-{i}"),
                    )
                })
                .collect::<Result<Vec<_>>>()?;
            assert!(runs.iter().all(|r| r.id == "shared"));
            let mut fingerprints = runs
                .iter()
                .map(|r| r.fingerprint.clone())
                .collect::<std::collections::BTreeSet<_>>();
            assert_eq!(fingerprints.len(), runs.len());
            let runs_by_fp = runs
                .iter()
                .map(|r| (r.fingerprint.clone(), r.directory.clone()))
                .collect::<std::collections::BTreeMap<_, _>>();

            let results = parallel_put(path.clone(), runs);
            let (successes, failures): (Vec<_>, Vec<_>) =
                results.into_iter().partition(Result::is_ok);
            assert_eq!(successes.len(), 1, "exactly one import must win");
            assert_eq!(failures.len(), 5);
            assert_eq!(successes[0].as_ref().unwrap(), "shared");
            for failure in failures {
                let error = format!("{:#}", failure.unwrap_err());
                assert!(
                    error.contains("conflicting evidence for run id"),
                    "unexpected error: {error}"
                );
            }

            {
                let mut store = Store::open(&path).await?;
                let stored = store.read(Some("shared"), None).await?;
                assert_eq!(stored.len(), 1);
                assert_eq!(stored[0].errors, ["conflicting_run_id"]);
                assert_eq!(stored[0].attempts.len(), 1);
                let winner_fp = stored[0].fingerprint.clone();
                assert_eq!(stored[0].directory, runs_by_fp[&winner_fp]);
                fingerprints.remove(&winner_fp);
            }

            let mut conn = raw(&path).await?;
            assert_eq!(count(&mut conn, "runs").await?, 1);
            assert_eq!(count(&mut conn, "records").await?, 1);
            assert_eq!(count(&mut conn, "cases").await?, 1);
            let rows =
                sqlx::query("SELECT fingerprint, directory FROM conflicts ORDER BY fingerprint")
                    .fetch_all(&mut conn)
                    .await?;
            let recorded = rows
                .into_iter()
                .map(|row| {
                    (
                        row.get::<String, _>("fingerprint"),
                        row.get::<String, _>("directory"),
                    )
                })
                .collect::<std::collections::BTreeMap<_, _>>();
            let expected = fingerprints
                .into_iter()
                .map(|fp| (fp.clone(), runs_by_fp[&fp].clone()))
                .collect::<std::collections::BTreeMap<_, _>>();
            assert_eq!(recorded, expected);
            conn.close().await?;
            Ok(())
        })
}

#[test]
fn interrupted_write_rolls_back_without_partial_records_and_can_reimport() -> Result<()> {
    tokio::runtime::Builder::new_current_thread()
        .build()?
        .block_on(async {
            let dir = tempdir()?;
            let root = dir.path().canonicalize()?;
            let path = root.join("index");
            let run = write_run(&root, "interrupted", "interrupted", "ok")?;
            let mut store = Store::open(&path).await?;
            let mut conn = raw(&path).await?;
            sqlx::raw_sql(
                "CREATE TRIGGER interrupt_cases BEFORE INSERT ON cases
                 WHEN NEW.name = 'case01'
                 BEGIN SELECT RAISE(ABORT, 'synthetic write interruption'); END;",
            )
            .execute(&mut conn)
            .await?;

            let error = store.put(&run).await.unwrap_err();
            assert!(
                format!("{error:#}").contains("synthetic write interruption"),
                "unexpected error: {error:#}"
            );
            assert!(store.read(Some("interrupted"), None).await?.is_empty());
            for table in ["runs", "records", "cases", "conflicts"] {
                assert_eq!(count(&mut conn, table).await?, 0, "stale rows in {table}");
            }

            sqlx::raw_sql("DROP TRIGGER interrupt_cases")
                .execute(&mut conn)
                .await?;
            conn.close().await?;

            assert_eq!(store.put(&run).await?, "interrupted");
            let stored = store.read(Some("interrupted"), None).await?;
            assert_eq!(stored.len(), 1);
            assert!(stored[0].errors.is_empty());
            assert_eq!(stored[0].attempts.len(), 1);
            assert_eq!(stored[0].attempts[0].name, "case01");
            let mut check = raw(&path).await?;
            assert_eq!(count(&mut check, "runs").await?, 1);
            assert_eq!(count(&mut check, "records").await?, 1);
            assert_eq!(count(&mut check, "cases").await?, 1);
            assert_eq!(count(&mut check, "conflicts").await?, 0);
            Ok(())
        })
}
