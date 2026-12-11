use crate::{data, open, q1, insert_obs, find_or_insert_profile};
use rusqlite::{Connection, TransactionBehavior, OptionalExtension};
use std::time::Instant;

fn eqp(c: &Connection, label: &str, sql: &str) {
    let mut st = c.prepare(&format!("EXPLAIN QUERY PLAN {sql}")).unwrap();
    let n = st.parameter_count();
    let ps: Vec<rusqlite::types::Value> = (0..n).map(|i| rusqlite::types::Value::Text(["2026-07-01", "2026-09-30", "x"][i.min(2)].to_string())).collect();
    let rows = st.query_map(rusqlite::params_from_iter(ps.iter()), |r| r.get::<_, String>(3)).unwrap();
    println!("EQP {label}:");
    for r in rows { println!("    {}", r.unwrap()); }
}

pub fn pct(mut v: Vec<f64>) -> String {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let p = |q: f64| v[((v.len() as f64 - 1.0) * q).round() as usize];
    format!("n={} p50={:.3}ms p90={:.3}ms p99={:.3}ms max={:.3}ms", v.len(), p(0.5), p(0.9), p(0.99), v[v.len()-1])
}

pub const Q_COUNTS: &str = "SELECT local_date, count(*), count(matched_adapter_position) FROM observation WHERE local_date BETWEEN ?1 AND ?2 GROUP BY local_date ORDER BY local_date";
pub const Q_ROWS: &str = "SELECT local_date, observation_number, captured_second, captured_nanosecond, offset_seconds, matched_adapter_position IS NOT NULL FROM observation WHERE local_date BETWEEN ?1 AND ?2 ORDER BY local_date, observation_number";
pub const Q_DAY: &str = "SELECT count(*), count(matched_adapter_position) FROM observation WHERE local_date = ?1";
pub const Q_CORR: &str = "SELECT correction_date, status, reason FROM manual_correction WHERE correction_date BETWEEN ?1 AND ?2 ORDER BY correction_date";
pub const Q_HOL: &str = "SELECT holiday_date FROM holiday WHERE holiday_date BETWEEN ?1 AND ?2 ORDER BY holiday_date";
const Q_AUDIT: &str = "SELECT observation_number, captured_second, captured_nanosecond, offset_seconds, local_date, profile_id, failure_step, failure_os_error_code, matched_adapter_position, matched_candidate_position, matched_pattern_position, snapshot FROM observation ORDER BY observation_number";

pub fn bench(path: &str) {
    let mut c = open(path);
    c.execute_batch("PRAGMA synchronous = NORMAL").unwrap();
    println!("journal_mode={} sqlite={}", q1(&c, "PRAGMA journal_mode"), q1(&c, "SELECT sqlite_version()"));
    for d in 1..=20 { let date = format!("2026-{:02}-{:02}", 1 + d % 12, 1 + d); c.execute("INSERT INTO holiday VALUES (?1) ON CONFLICT DO NOTHING", [&date]).unwrap();
        c.execute("INSERT INTO manual_correction VALUES (?1, 'remote', NULL) ON CONFLICT (correction_date) DO UPDATE SET status = excluded.status, reason = excluded.reason", [&date]).unwrap(); }
    for (l, q) in [("sample counts", Q_DAY), ("range counts", Q_COUNTS), ("range rows", Q_ROWS), ("corrections", Q_CORR), ("holidays range", Q_HOL),
        ("holidays all", "SELECT holiday_date FROM holiday ORDER BY holiday_date"),
        ("next number", "SELECT coalesce(max(observation_number), 0) + 1 FROM observation"),
        ("profile lookup", "SELECT profile_id FROM detection_profile WHERE content_key = ?1"),
        ("corrections unbounded", "SELECT correction_date, status, reason FROM manual_correction ORDER BY correction_date"),
        ("corrections lower", "SELECT correction_date, status, reason FROM manual_correction WHERE correction_date >= ?1 ORDER BY correction_date"),
        ("profile-in-use trigger probe", "SELECT 1 FROM observation WHERE profile_id = ?1"),
        ("audit scan", Q_AUDIT)] { eqp(&c, l, q); }
    let new_obs = data::generate(400, 1, 7);
    for (sync, skip, count) in [("NORMAL", 0usize, 200usize), ("FULL", 200, 100)] {
        c.execute_batch(&format!("PRAGMA synchronous = {sync}")).unwrap();
        let mut v = vec![];
        for o in new_obs.iter().skip(skip).take(count) {
            let sec = o.sec + 31_536_000;
            let o2 = data::Obs { sec, nanos: o.nanos, offset: o.offset, local_date: data::local_date(sec, o.offset), failure: o.failure.clone(), snapshot: o.snapshot.clone(), matched: o.matched, profile_id: 1 };
            let t = Instant::now();
            let tx = c.transaction_with_behavior(TransactionBehavior::Immediate).unwrap();
            assert_eq!(find_or_insert_profile(&tx, 1, "both", &["corp.example", "*.corp.example"]), 1);
            insert_obs(&tx, 'B', &o2);
            let _: (i64, i64) = tx.prepare_cached(Q_DAY).unwrap().query_row([&o2.local_date], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
            tx.commit().unwrap();
            v.push(t.elapsed().as_secs_f64() * 1e3);
        }
        println!("sample txn synchronous={sync}: {}", pct(v));
    }
    for sync in ["NORMAL", "FULL"] {
        let mut v = vec![];
        for _ in 0..100 {
            let t = Instant::now();
            c.execute_batch(&format!("PRAGMA synchronous = {sync}")).unwrap();
            let tx = c.transaction_with_behavior(TransactionBehavior::Immediate).unwrap();
            let n: Option<i64> = tx.query_row("UPDATE backup_reservation SET last_reserved = last_reserved + 1 RETURNING last_reserved", [], |r| r.get(0)).optional().unwrap();
            if n.is_none() { tx.query_row("INSERT INTO backup_reservation (singleton, last_reserved) VALUES (1, 1) RETURNING last_reserved", [], |r| r.get::<_, i64>(0)).unwrap(); }
            tx.commit().unwrap();
            c.execute_batch("PRAGMA synchronous = NORMAL").unwrap();
            v.push(t.elapsed().as_secs_f64() * 1e3);
        }
        println!("reservation synchronous={sync}: {}", pct(v));
    }
    for (l, q, a, b) in [("quarter counts", Q_COUNTS, "2026-07-01", "2026-09-30"), ("quarter rows", Q_ROWS, "2026-07-01", "2026-09-30"), ("year rows", Q_ROWS, "2026-01-01", "2026-12-31")] {
        let mut v = vec![]; let mut rows = 0;
        for _ in 0..20 { let t = Instant::now(); let tx = c.transaction().unwrap();
            { let mut st = tx.prepare_cached(q).unwrap(); let mut rs = st.query([a, b]).unwrap(); rows = 0; while rs.next().unwrap().is_some() { rows += 1; } }
            { let mut st = tx.prepare_cached(Q_CORR).unwrap(); let mut rs = st.query([a, b]).unwrap(); while rs.next().unwrap().is_some() {} }
            { let mut st = tx.prepare_cached(Q_HOL).unwrap(); let mut rs = st.query([a, b]).unwrap(); while rs.next().unwrap().is_some() {} }
            tx.commit().unwrap(); v.push(t.elapsed().as_secs_f64() * 1e3); }
        println!("{l} ({rows} rows) read txn: {}", pct(v));
    }
    let t = Instant::now();
    { let mut st = c.prepare(Q_AUDIT).unwrap(); let mut rs = st.query([]).unwrap(); let mut bytes = 0usize; while let Some(r) = rs.next().unwrap() { let b: Option<Vec<u8>> = r.get(11).unwrap(); bytes += b.map_or(0, |b| b.len()); } println!("audit full scan: {:.0} ms, snapshot bytes {bytes}", t.elapsed().as_secs_f64()*1e3); }
    let t = Instant::now();
    { let tx = c.transaction_with_behavior(TransactionBehavior::Immediate).unwrap(); find_or_insert_profile(&tx, 1, "primary", &["new.example"]); tx.rollback().unwrap(); }
    println!("new profile insert (profile-in-use scan trigger), rolled back: {:.1} ms", t.elapsed().as_secs_f64()*1e3);
    for p in ["quick_check", "integrity_check", "foreign_key_check"] {
        let t = Instant::now(); let mut st = c.prepare(&format!("PRAGMA {p}")).unwrap(); let mut rs = st.query([]).unwrap(); let mut out = vec![];
        while let Some(r) = rs.next().unwrap() { let v: rusqlite::types::Value = r.get(0).unwrap(); out.push(format!("{v:?}")); }
        println!("PRAGMA {p}: {:.0} ms -> {:?}", t.elapsed().as_secs_f64()*1e3, out.iter().take(3).collect::<Vec<_>>());
    }
    let t = Instant::now(); drop(c); println!("close (checkpoint + WAL delete): {:.0} ms", t.elapsed().as_secs_f64()*1e3);
}
