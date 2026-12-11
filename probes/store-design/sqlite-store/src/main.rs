mod data;
mod schema;
mod bench;
mod exps;
mod fin;
use rusqlite::{params, Connection, OpenFlags, TransactionBehavior, OptionalExtension};
use std::time::Instant;

pub const APP_ID: i64 = 0x524F_4C4C; // "ROLL"

pub fn open(path: &str) -> Connection {
    let c = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE | OpenFlags::SQLITE_OPEN_NO_MUTEX).unwrap();
    c.execute_batch("PRAGMA foreign_keys = ON; PRAGMA trusted_schema = OFF;").unwrap();
    c
}

pub fn q1(c: &Connection, sql: &str) -> String {
    c.query_row(sql, [], |r| { let v: rusqlite::types::Value = r.get(0)?; Ok(format!("{v:?}")) }).unwrap()
}

fn profile_key(rules: u32, sources: &str, patterns: &[&str]) -> Vec<u8> {
    let mut k = rules.to_le_bytes().to_vec(); k.extend_from_slice(sources.as_bytes()); k.push(0);
    for p in patterns { k.extend_from_slice(&(p.len() as u32).to_le_bytes()); k.extend_from_slice(p.as_bytes()); }
    k
}

pub fn find_or_insert_profile(c: &Connection, rules: u32, sources: &str, patterns: &[&str]) -> i64 {
    let key = profile_key(rules, sources, patterns);
    if let Some(id) = c.prepare_cached("SELECT profile_id FROM detection_profile WHERE content_key = ?1").unwrap().query_row([&key], |r| r.get(0)).optional().unwrap() { return id; }
    let id: i64 = c.query_row("INSERT INTO detection_profile (profile_id, rules_version, admitted_sources, content_key) \
        VALUES ((SELECT coalesce(max(profile_id), 0) + 1 FROM detection_profile), ?1, ?2, ?3) RETURNING profile_id", params![rules, sources, key], |r| r.get(0)).unwrap();
    for (i, p) in patterns.iter().enumerate() {
        c.execute("INSERT INTO profile_pattern (profile_id, pattern_position, pattern_text) VALUES (?1, ?2, ?3)", params![id, i as i64, p]).unwrap();
    }
    id
}

pub fn create(c: &mut Connection, variant: char) {
    let tx = c.transaction_with_behavior(TransactionBehavior::Immediate).unwrap();
    tx.execute_batch(&schema::ddl(variant)).unwrap();
    tx.execute_batch(&format!("PRAGMA application_id = {APP_ID}; PRAGMA user_version = 1;")).unwrap();
    find_or_insert_profile(&tx, 1, "both", &["corp.example", "*.corp.example"]);
    tx.commit().unwrap();
}

const INS_HEAD: &str = "INSERT INTO observation (observation_number, captured_second, captured_nanosecond, offset_seconds, local_date, profile_id, \
 failure_step, failure_os_error_code, matched_adapter_position, matched_candidate_position, matched_pattern_position";
const NEXT: &str = "(SELECT coalesce(max(observation_number), 0) + 1 FROM observation)";
pub fn insert_obs(c: &Connection, variant: char, o: &data::Obs) -> i64 {
    let (fs, fc) = match &o.failure { Some((s, code)) => (Some(s.as_str()), *code), None => (None, None) };
    let (ma, mc, mp) = match o.matched { Some((a, b, p)) => (Some(a), Some(b), Some(p)), None => (None, None, None) };
    match variant {
        'B' => {
            let blob = o.snapshot.as_ref().map(data::encode);
            let mut st = c.prepare_cached(&format!("{INS_HEAD}, snapshot) VALUES ({NEXT}, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11) RETURNING observation_number")).unwrap();
            st.query_row(params![o.sec, o.nanos, o.offset, o.local_date, o.profile_id, fs, fc, ma, mc, mp, blob], |r| r.get(0)).unwrap()
        }
        'C' => {
            let sid: Option<i64> = o.snapshot.as_ref().map(|s| {
                let blob = data::encode(s);
                let last: Option<(i64, Vec<u8>)> = c.prepare_cached("SELECT snapshot_id, content FROM snapshot ORDER BY snapshot_id DESC LIMIT 1").unwrap()
                    .query_row([], |r| Ok((r.get(0)?, r.get(1)?))).optional().unwrap();
                match last { Some((id, b)) if b == blob => id, _ => c.prepare_cached("INSERT INTO snapshot (snapshot_id, content) VALUES ((SELECT coalesce(max(snapshot_id), 0) + 1 FROM snapshot), ?1) RETURNING snapshot_id").unwrap()
                    .query_row([&blob], |r| r.get(0)).unwrap() }
            });
            let mut st = c.prepare_cached(&format!("{INS_HEAD}, snapshot_id) VALUES ({NEXT}, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11) RETURNING observation_number")).unwrap();
            st.query_row(params![o.sec, o.nanos, o.offset, o.local_date, o.profile_id, fs, fc, ma, mc, mp, sid], |r| r.get(0)).unwrap()
        }
        'N' => {
            let mut st = c.prepare_cached(&format!("{INS_HEAD}) VALUES ({NEXT}, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10) RETURNING observation_number")).unwrap();
            let n: i64 = st.query_row(params![o.sec, o.nanos, o.offset, o.local_date, o.profile_id, fs, fc, ma, mc, mp], |r| r.get(0)).unwrap();
            if let Some(s) = &o.snapshot {
                let n16 = |v: &Vec<u16>| v.iter().flat_map(|u| u.to_le_bytes()).collect::<Vec<u8>>();
                for (ai, a) in s.adapters.iter().enumerate() {
                    c.prepare_cached("INSERT INTO adapter VALUES (?1, ?2, ?3, ?4)").unwrap().execute(params![n, ai as i64, n16(&a.name), n16(&a.kind)]).unwrap();
                    for (ci, cd) in a.candidates.iter().enumerate() {
                        c.prepare_cached("INSERT INTO suffix_candidate VALUES (?1, ?2, ?3, ?4, ?5)").unwrap().execute(params![n, ai as i64, ci as i64, if cd.search {"search"} else {"primary"}, n16(&cd.value)]).unwrap();
                    }
                    for (pi, ip) in a.addrs.iter().enumerate() {
                        c.prepare_cached("INSERT INTO adapter_address VALUES (?1, ?2, ?3, ?4)").unwrap().execute(params![n, ai as i64, pi as i64, *ip as i64]).unwrap();
                    }
                }
            }
            n
        }
        _ => unreachable!(),
    }
}
fn populate(variant: char, path: &str, n: usize, run: u64) {
    for s in ["", "-wal", "-shm"] { let _ = std::fs::remove_file(format!("{path}{s}")); }
    let obs = data::generate(n, run, 42);
    let content: usize = obs.iter().map(|o| o.snapshot.as_ref().map_or(0, data::content_bytes) + 16).sum();
    let blob: usize = obs.iter().map(|o| o.snapshot.as_ref().map_or(0, |s| data::encode(s).len())).sum();
    let mut c = open(path);
    c.query_row("PRAGMA journal_mode = WAL", [], |r| r.get::<_, String>(0)).unwrap();
    c.execute_batch("PRAGMA synchronous = NORMAL").unwrap();
    create(&mut c, variant);
    let t = Instant::now();
    for chunk in obs.chunks(1000) {
        let tx = c.transaction_with_behavior(TransactionBehavior::Immediate).unwrap();
        for o in chunk { insert_obs(&tx, variant, o); }
        tx.commit().unwrap();
    }
    let el = t.elapsed();
    c.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(())).unwrap();
    let pages: i64 = c.query_row("PRAGMA page_count", [], |r| r.get(0)).unwrap();
    let free: i64 = c.query_row("PRAGMA freelist_count", [], |r| r.get(0)).unwrap();
    drop(c);
    let size = std::fs::metadata(path).unwrap().len();
    println!("variant={variant} n={n} run={run} insert_s={:.1} file_bytes={size} pages={pages} free={free} per_obs={:.0} content_model_bytes={content} ({:.0}/obs) blob_bytes={blob}",
        el.as_secs_f64(), size as f64 / n as f64, content as f64 / n as f64);
    let c = open(path);
    let mut st = c.prepare("SELECT name, sum(pgsize), sum(ncell), sum(payload), sum(unused) FROM dbstat GROUP BY name ORDER BY 2 DESC").unwrap();
    let rows = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?, r.get::<_, i64>(3)?, r.get::<_, i64>(4)?))).unwrap();
    for r in rows { let (n, b, cells, pay, un) = r.unwrap(); if b > 8192 { println!("  {n:32} bytes={b:>11} cells={cells:>9} payload={pay:>11} unused={un:>9}"); } }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a[1].as_str() {
        "populate" => populate(a[2].chars().next().unwrap(), &a[3], a[4].parse().unwrap(), a[5].parse().unwrap()),
        "bench" => bench::bench(&a[2]),
        "constraints" => exps::constraints(&a[2]),
        "locks" => exps::locks(&a[2]),
        "backup" => exps::backup(&a[2], &a[3]),
        "final" => fin::run(&a[2]),
        "pin" => fin::pin(&a[2], &a[3]),
        _ => panic!(),
    }
}
