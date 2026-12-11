use crate::{q1, insert_obs, data, APP_ID};
use rusqlite::{params, Connection, OpenFlags, TransactionBehavior, OptionalExtension, config::DbConfig};
use std::time::{Duration, Instant};
pub const DDL: &str = include_str!("final.sql");
pub const TRIG: &str = include_str!("final_triggers.sql");

pub fn configure(c: &Connection, busy_ms: u64) {
    c.busy_timeout(Duration::from_millis(busy_ms)).unwrap();
    for (k, v) in [(DbConfig::SQLITE_DBCONFIG_ENABLE_FKEY, true), (DbConfig::SQLITE_DBCONFIG_TRUSTED_SCHEMA, false), (DbConfig::SQLITE_DBCONFIG_DEFENSIVE, true),
        (DbConfig::SQLITE_DBCONFIG_DQS_DML, false), (DbConfig::SQLITE_DBCONFIG_DQS_DDL, false), (DbConfig::SQLITE_DBCONFIG_ENABLE_ATTACH_CREATE, false),
        (DbConfig::SQLITE_DBCONFIG_ENABLE_ATTACH_WRITE, false)] { assert_eq!(c.set_db_config(k, v).unwrap(), v); }
    c.execute_batch("PRAGMA cell_size_check = ON").unwrap();
}

pub fn open_store(path: &str) -> Connection {
    // pre-open header check (std::fs only)
    match std::fs::read(path) { Ok(b) if b.len() >= 100 => {
        assert_eq!(&b[0..16], b"SQLite format 3\0"); assert_eq!(i32::from_be_bytes(b[68..72].try_into().unwrap()) as i64, APP_ID); }
        Ok(b) => assert!(b.is_empty(), "short non-empty file"), Err(_) => {} }
    let mut c = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE | OpenFlags::SQLITE_OPEN_NO_MUTEX).unwrap();
    configure(&c, 5000);
    let (app, uv, enc, n): (i64, i64, String, i64) = { let tx = c.transaction().unwrap();
        let r = (tx.query_row("PRAGMA application_id", [], |r| r.get(0)).unwrap(), tx.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap(),
                 tx.query_row("PRAGMA encoding", [], |r| r.get(0)).unwrap(), tx.query_row("SELECT count(*) FROM sqlite_schema", [], |r| r.get(0)).unwrap()); tx.commit().unwrap(); r };
    if n == 0 && app == 0 && uv == 0 {
        let tx = c.transaction_with_behavior(TransactionBehavior::Immediate).unwrap();
        let n2: i64 = tx.query_row("SELECT count(*) FROM sqlite_schema", [], |r| r.get(0)).unwrap();
        if n2 == 0 { tx.execute_batch(DDL).unwrap(); tx.execute_batch(TRIG).unwrap(); tx.execute_batch(&format!("PRAGMA application_id = {APP_ID}; PRAGMA user_version = 1;")).unwrap(); }
        tx.commit().unwrap();
    } else { assert_eq!((app, uv, enc.as_str()), (APP_ID, 1, "UTF-8")); }
    let jm: String = c.query_row("PRAGMA journal_mode", [], |r| r.get(0)).unwrap();
    if jm != "wal" { let jm2: String = c.query_row("PRAGMA journal_mode = WAL", [], |r| r.get(0)).unwrap(); assert_eq!(jm2, "wal"); }
    c.execute_batch("PRAGMA synchronous = NORMAL").unwrap();
    c
}

pub fn schema_rows(c: &Connection) -> Vec<(String, String, String, Option<String>)> {
    let mut st = c.prepare("SELECT type, name, tbl_name, sql FROM sqlite_schema WHERE name NOT IN ('sqlite_stat1', 'sqlite_stat4') ORDER BY type, name").unwrap();
    st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))).unwrap().map(|x| x.unwrap()).collect()
}

pub fn fip(c: &Connection, rules: u32, sources: &str, patterns: &[&str]) -> i64 {
    let mut key = rules.to_le_bytes().to_vec(); key.extend_from_slice(sources.as_bytes()); for p in patterns { key.extend_from_slice(&(p.len() as u32).to_le_bytes()); key.extend_from_slice(p.as_bytes()); }
    if let Some(id) = c.prepare_cached("SELECT profile_id FROM detection_profile WHERE content_key = ?1").unwrap().query_row([&key], |r| r.get(0)).optional().unwrap() { return id; }
    let id: i64 = c.query_row("INSERT INTO detection_profile (profile_id, rules_version, admitted_sources, first_observation_number, content_key) \
        VALUES ((SELECT coalesce(max(profile_id), 0) + 1 FROM detection_profile), ?1, ?2, (SELECT coalesce(max(observation_number), 0) + 1 FROM observation), ?3) RETURNING profile_id", params![rules, sources, key], |r| r.get(0)).unwrap();
    for (i, p) in patterns.iter().enumerate() { c.execute("INSERT INTO profile_pattern VALUES (?1, ?2, ?3)", params![id, i as i64, p]).unwrap(); }
    id
}
pub fn run(dir: &str) {
    let path = format!("{dir}/final.db"); for s in ["", "-wal", "-shm", "-journal"] { let _ = std::fs::remove_file(format!("{path}{s}")); }
    let t = Instant::now(); let mut c = open_store(&path); println!("create+open new store: {:.1} ms; journal_mode={} synchronous={} foreign_keys={} busy_timeout={}", t.elapsed().as_secs_f64()*1e3, q1(&c, "PRAGMA journal_mode"), q1(&c, "PRAGMA synchronous"), q1(&c, "PRAGMA foreign_keys"), q1(&c, "PRAGMA busy_timeout"));
    let expected = schema_rows(&c);
    println!("schema rows: {}", expected.len());
    { let tx = c.transaction_with_behavior(TransactionBehavior::Immediate).unwrap(); assert_eq!(fip(&tx, 1, "both", &["corp.example", "*.corp.example"]), 1); tx.commit().unwrap(); }
    let obs = data::generate(105120, 12, 42);
    let t = Instant::now();
    for chunk in obs.chunks(1000) { let tx = c.transaction_with_behavior(TransactionBehavior::Immediate).unwrap(); for o in chunk { insert_obs(&tx, 'C', o); } tx.commit().unwrap(); }
    println!("populated 105120 (run=12) in {:.1} s", t.elapsed().as_secs_f64());
    let try_ = |c: &Connection, l: &str, s: &str| match c.execute_batch(s) { Ok(()) => println!("  OK      {l}"), Err(e) => println!("  REJECT  {l}: {e}") };
    try_(&c, "append pattern to used profile 1", "INSERT INTO profile_pattern VALUES (1, 2, 'late.example')");
    try_(&c, "profile with stale first_observation_number", "INSERT INTO detection_profile VALUES (2, 1, 'both', 5, x'aa')");
    let t = Instant::now(); { let tx = c.transaction_with_behavior(TransactionBehavior::Immediate).unwrap(); let id = fip(&tx, 1, "primary", &["new.example", "*.new.example"]);
        println!("  new profile {id} with 2 patterns at 1-year size: {:.2} ms", t.elapsed().as_secs_f64()*1e3);
        let o = &data::generate(1, 1, 5)[0]; let sec = o.sec + 31_536_000;
        let o2 = data::Obs { sec, nanos: 1, offset: 0, local_date: data::local_date(sec, 0), failure: None, snapshot: o.snapshot.clone(), matched: None, profile_id: id };
        insert_obs(&tx, 'C', &o2);
        try_(&tx, "append pattern to profile used in same txn", &format!("INSERT INTO profile_pattern VALUES ({id}, 2, 'x.example')"));
        tx.commit().unwrap(); }
    try_(&c, "user_version change rolled back", "BEGIN; PRAGMA user_version = 77; ROLLBACK;");
    println!("  user_version now {}", q1(&c, "PRAGMA user_version"));
    for (l, q) in [("latest snapshot", "SELECT snapshot_id, content FROM snapshot ORDER BY snapshot_id DESC LIMIT 1"), ("history rows", crate::bench::Q_ROWS),
        ("observation insert trigger: max", "SELECT coalesce(max(observation_number), 0) FROM observation"),
        ("pattern trigger probe", "SELECT 1 FROM observation WHERE observation_number >= ?1 AND profile_id = ?2")] {
        let mut st = c.prepare(&format!("EXPLAIN QUERY PLAN {q}")).unwrap(); let n = st.parameter_count();
        let ps: Vec<i64> = (0..n).map(|_| 1).collect();
        let rows: Vec<String> = st.query_map(rusqlite::params_from_iter(ps.iter()), |r| r.get::<_, String>(3)).unwrap().map(|x| x.unwrap()).collect(); println!("EQP {l}: {rows:?}"); }
    let mut v = vec![];
    for o in data::generate(200, 12, 11).iter() { let sec = o.sec + 31_536_000; let o2 = data::Obs { sec, nanos: o.nanos, offset: o.offset, local_date: data::local_date(sec, o.offset), failure: o.failure.clone(), snapshot: o.snapshot.clone(), matched: o.matched, profile_id: 1 };
        let t = Instant::now(); let tx = c.transaction_with_behavior(TransactionBehavior::Immediate).unwrap(); fip(&tx, 1, "both", &["corp.example", "*.corp.example"]); insert_obs(&tx, 'C', &o2);
        let mut st = tx.prepare_cached("SELECT observation_number, captured_second, captured_nanosecond, offset_seconds, matched_adapter_position IS NOT NULL FROM observation WHERE local_date = ?1 ORDER BY observation_number").unwrap();
        let mut rs = st.query([&o2.local_date]).unwrap(); while rs.next().unwrap().is_some() {} drop(rs); drop(st); tx.commit().unwrap(); v.push(t.elapsed().as_secs_f64()*1e3); }
    println!("sample txn (dedup variant, NORMAL): {}", crate::bench::pct(v));
    // snapshot isolation of deferred read txn
    let other = open_store(&path);
    { let tx = c.transaction().unwrap(); let a: i64 = tx.query_row("SELECT count(*) FROM observation", [], |r| r.get(0)).unwrap();
      other.execute_batch("INSERT INTO holiday VALUES ('2027-01-01')").unwrap();
      let o = &data::generate(1, 1, 6)[0]; let sec = o.sec + 40_000_000; let o2 = data::Obs { sec, nanos: 0, offset: 0, local_date: data::local_date(sec, 0), failure: None, snapshot: o.snapshot.clone(), matched: None, profile_id: 1 };
      insert_obs(&other, 'C', &o2);
      let b: i64 = tx.query_row("SELECT count(*) FROM observation", [], |r| r.get(0)).unwrap(); let h: i64 = tx.query_row("SELECT count(*) FROM holiday", [], |r| r.get(0)).unwrap();
      println!("deferred read txn: count before={a} after concurrent commit={b}; holidays seen={h}"); tx.commit().unwrap(); }
    drop(other);
    c.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(())).unwrap();
    println!("file bytes after 1 year (run=12): {}", std::fs::metadata(&path).unwrap().len());
    let dest = format!("{dir}/final-artifact.db"); for s in ["", "-journal"] { let _ = std::fs::remove_file(format!("{dest}{s}")); }
    let held = std::fs::OpenOptions::new().read(true).write(true).create_new(true).open(&dest).unwrap();
    let t = Instant::now(); let r = c.execute("VACUUM INTO ?1", [&dest]); println!("VACUUM INTO with DEFENSIVE on and ATTACH_CREATE/WRITE off: {:?} in {:.0} ms", r.map_err(|e| e.to_string()), t.elapsed().as_secs_f64()*1e3);
    use std::io::{Read, Seek}; let mut h = &held; h.seek(std::io::SeekFrom::Start(0)).unwrap(); let mut hdr = [0u8; 100]; h.read_exact(&mut hdr).unwrap();
    let pgsz = u16::from_be_bytes([hdr[16], hdr[17]]) as u64; let npages = u32::from_be_bytes(hdr[28..32].try_into().unwrap()) as u64;
    println!("held-handle check: len={} header page_size*page_count={} app_id={:#x} format={}/{}", held.metadata().unwrap().len(), pgsz * npages, u32::from_be_bytes(hdr[68..72].try_into().unwrap()), hdr[18], hdr[19]);
    let a = Connection::open_with_flags(&dest, OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX).unwrap();
    let t = Instant::now(); println!("artifact integrity_check={} in {:.0} ms; schema equal to expected={}", q1(&a, "PRAGMA integrity_check"), t.elapsed().as_secs_f64()*1e3, schema_rows(&a) == expected);
    drop(a); drop(held);
    let t = Instant::now(); match c.close() { Ok(()) => println!("close ok {:.0} ms", t.elapsed().as_secs_f64()*1e3), Err((_c, e)) => println!("close err {e}") }
    let c2 = open_store(&path); println!("reopen: structure equal={}", schema_rows(&c2) == expected);
}

pub fn pin(dir: &str, src: &str) {
    use std::os::windows::fs::OpenOptionsExt;
    let dest = format!("{dir}/pinned.db"); for s in ["", "-journal", "-moved"] { let _ = std::fs::remove_file(format!("{dest}{s}")); }
    let held = std::fs::OpenOptions::new().read(true).write(true).create_new(true).share_mode(1 | 2).open(&dest).unwrap();
    println!("rename while pinned: {:?}", std::fs::rename(&dest, format!("{dest}-moved")).map_err(|e| e.to_string()));
    println!("delete while pinned: {:?}", std::fs::remove_file(&dest).map_err(|e| e.to_string()));
    let c = open_store(src);
    println!("VACUUM INTO pinned file: {:?}", c.execute("VACUUM INTO ?1", [&dest]).map_err(|e| e.to_string()));
    println!("held len after copy: {}", held.metadata().unwrap().len());
    drop(held);
    println!("rename after release: {:?}", std::fs::rename(&dest, format!("{dest}-moved")).map_err(|e| e.to_string()));
}
