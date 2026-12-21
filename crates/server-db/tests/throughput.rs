//! Disk-backed latency benchmark. Run with the release profile and --nocapture.
mod support;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use support::Database;
use tokio::{sync::Barrier, task::JoinSet};

const SAMPLES: usize = 1_000;

fn report(label: &str, times: &mut [Duration]) {
    assert_eq!(times.len(), SAMPLES);
    times.sort_unstable();
    // Nearest rank percentiles, retaining nanoseconds even for sub-ms operations.
    let percentile = |p: usize| times[(p * SAMPLES).div_ceil(100) - 1].as_nanos();
    println!(
        "{label} n={SAMPLES} p50={} ns p99={} ns",
        percentile(50),
        percentile(99)
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn bench_db_reactor_throughput() -> Result<(), Box<dyn std::error::Error>> {
    let files = Database::new()?;
    let db = files.open()?;
    let mode: String =
        rusqlite::Connection::open(files.path())?
            .query_row("PRAGMA journal_mode", [], |row| row.get(0))?;
    assert_eq!(mode, "wal");
    let (a, c) = db
        .create_guest(1, "Benchmark".into(), [0; 12], None)
        .await?;
    let mut reads = Vec::with_capacity(SAMPLES);
    for _ in 0..SAMPLES {
        let start = Instant::now();
        let reply = db.character_sheet(a, c).await?;
        reads.push(start.elapsed());
        assert_eq!(reply.char_id, c);
    }
    report("WAL sequential character_sheet", &mut reads);
    let start_line = Arc::new(Barrier::new(SAMPLES + 1));
    let mut jobs = JoinSet::new();
    let before = db.metrics();
    for _ in 0..SAMPLES {
        let handle = db.clone();
        let gate = start_line.clone();
        jobs.spawn(async move {
            let herb = "mat_ley_herb".to_owned();
            gate.wait().await;
            let start = Instant::now();
            let reply = handle.record_harvest(a, c, herb, 1).await;
            reply.map(|_| start.elapsed())
        });
    }
    let wall = Instant::now();
    start_line.wait().await;
    let mut writes = Vec::with_capacity(SAMPLES);
    while let Some(result) = jobs.join_next().await {
        writes.push(result??);
    }
    let elapsed = wall.elapsed();
    let after = db.metrics();
    let batches = after.total_batches - before.total_batches;
    assert_eq!(after.total_commands - before.total_commands, SAMPLES as u64);
    assert!((1..SAMPLES as u64).contains(&batches));
    assert_eq!(
        db.character_sheet(a, c).await?.inventory["mat_ley_herb"],
        1_000
    );
    report("WAL concurrent record_harvest", &mut writes);
    println!(
        "write batches={batches} elapsed={} ns throughput={} writes/s",
        elapsed.as_nanos(),
        1_000_000_000 * SAMPLES as u128 / elapsed.as_nanos()
    );
    db.close().await?;
    Ok(())
}
