use crate::{open, q1, create};
use rusqlite::Connection;

fn try_sql(c: &Connection, label: &str, sql: &str) {
    match c.execute_batch(sql) { Ok(()) => println!("  OK      {label}"), Err(e) => println!("  REJECT  {label}: {e}") }
}

pub fn constraints(dir: &str) {
    let path = format!("{dir}/constraints.db"); for s in ["", "-wal", "-shm", "-journal"] { let _ = std::fs::remove_file(format!("{path}{s}")); }
    let mut c = open(&path);
    println!("foreign_keys={} trusted_schema={}", q1(&c, "PRAGMA foreign_keys"), q1(&c, "PRAGMA trusted_schema"));
    create(&mut c, 'B');
    let cols = "observation_number, captured_second, captured_nanosecond, offset_seconds, local_date, profile_id, failure_step, failure_os_error_code, matched_adapter_position, matched_candidate_position, matched_pattern_position, snapshot";
    let ins = |num: &str, rest: &str| format!("INSERT INTO observation ({cols}) VALUES ({num}, {rest})");
    let ok = "1767243600, 5, -18000, '2026-01-01', 1, NULL, NULL, NULL, NULL, NULL, x'0100'";
    try_sql(&c, "valid completed office", &ins("1", "1767243600, 5, -18000, '2026-01-01', 1, NULL, NULL, 0, 0, 1, x'0100'"));
    try_sql(&c, "valid failed", &ins("2", "1767243600, 5, -18000, '2026-01-01', 1, 'adapters.enumerate', 87, NULL, NULL, NULL, NULL"));
    try_sql(&c, "number not greater than max", &ins("2", ok));
    try_sql(&c, "INSERT OR REPLACE existing number", &format!("INSERT OR REPLACE INTO observation ({cols}) VALUES (1, {ok})"));
    for (l, v) in [("text in INTEGER column", "'abc', 5, -18000, '2026-01-01', 1, NULL, NULL, NULL, NULL, NULL, x'0100'"),
        ("integer-looking text '1767243600' in INTEGER column", "'1767243600', 5, -18000, '2026-01-03', 1, NULL, NULL, NULL, NULL, NULL, x'0100'"),
        ("real in INTEGER column", "1.5, 5, -18000, '2026-01-01', 1, NULL, NULL, NULL, NULL, NULL, x'0100'"),
        ("nanos 1e9", "1767243600, 1000000000, -18000, '2026-01-01', 1, NULL, NULL, NULL, NULL, NULL, x'0100'"),
        ("offset 93600", "1767243600, 5, 93600, '2026-01-01', 1, NULL, NULL, NULL, NULL, NULL, x'0100'"),
        ("date 2026-02-30", "1767243600, 5, -18000, '2026-02-30', 1, NULL, NULL, NULL, NULL, NULL, x'0100'"),
        ("date 2026-1-01", "1767243600, 5, -18000, '2026-1-01', 1, NULL, NULL, NULL, NULL, NULL, x'0100'"),
        ("date 2026-01-01T00", "1767243600, 5, -18000, '2026-01-01T00', 1, NULL, NULL, NULL, NULL, NULL, x'0100'"),
        ("date as integer 20260101", "1767243600, 5, -18000, 20260101, 1, NULL, NULL, NULL, NULL, NULL, x'0100'"),
        ("partial provenance", "1767243600, 5, -18000, '2026-01-01', 1, NULL, NULL, 0, NULL, NULL, x'0100'"),
        ("failed with provenance", "1767243600, 5, -18000, '2026-01-01', 1, 'x', NULL, 0, 0, 0, NULL"),
        ("failed with snapshot", "1767243600, 5, -18000, '2026-01-01', 1, 'x', NULL, NULL, NULL, NULL, x'0100'"),
        ("neither snapshot nor failure", "1767243600, 5, -18000, '2026-01-01', 1, NULL, NULL, NULL, NULL, NULL, NULL"),
        ("os error without step", "1767243600, 5, -18000, '2026-01-01', 1, NULL, 5, NULL, NULL, NULL, x'0100'"),
        ("step with uppercase", "1767243600, 5, -18000, '2026-01-01', 1, 'Adapters', NULL, NULL, NULL, NULL, NULL"),
        ("step with space", "1767243600, 5, -18000, '2026-01-01', 1, 'a b', NULL, NULL, NULL, NULL, NULL"),
        ("step empty", "1767243600, 5, -18000, '2026-01-01', 1, '', NULL, NULL, NULL, NULL, NULL"),
        ("os error 0", "1767243600, 5, -18000, '2026-01-01', 1, 'x', 0, NULL, NULL, NULL, NULL"),
        ("os error 4294967296", "1767243600, 5, -18000, '2026-01-01', 1, 'x', 4294967296, NULL, NULL, NULL, NULL"),
        ("pattern position 5 not in profile", "1767243600, 5, -18000, '2026-01-01', 1, NULL, NULL, 0, 0, 5, x'0100'"),
        ("unknown profile", "1767243600, 5, -18000, '2026-01-01', 99, NULL, NULL, NULL, NULL, NULL, x'0100'"),
        ("snapshot wrong format byte", "1767243600, 5, -18000, '2026-01-01', 1, NULL, NULL, NULL, NULL, NULL, x'0200'"),
        ("snapshot as TEXT", "1767243600, 5, -18000, '2026-01-01', 1, NULL, NULL, NULL, NULL, NULL, 'ab'")] {
        try_sql(&c, l, &ins("(SELECT max(observation_number) + 1 FROM observation)", v));
    }
    try_sql(&c, "step with dash/dot/underscore/digit (valid)", &ins("(SELECT max(observation_number) + 1 FROM observation)", "1767243600, 5, -18000, '2026-01-01', 1, 'a-b.c_d9', NULL, NULL, NULL, NULL, NULL"));
    try_sql(&c, "step 64 bytes (valid)", &ins("(SELECT max(observation_number) + 1 FROM observation)", &format!("1767243600, 5, -18000, '2026-01-01', 1, '{}', NULL, NULL, NULL, NULL, NULL", "a".repeat(64))));
    try_sql(&c, "step 65 bytes", &ins("(SELECT max(observation_number) + 1 FROM observation)", &format!("1767243600, 5, -18000, '2026-01-01', 1, '{}', NULL, NULL, NULL, NULL, NULL", "a".repeat(65))));
    try_sql(&c, "date 0000-01-01 (valid?)", &ins("(SELECT max(observation_number) + 1 FROM observation)", "1767243600, 5, -18000, '0000-01-01', 1, NULL, NULL, NULL, NULL, NULL, x'0100'"));
    try_sql(&c, "date 2024-02-29 (valid)", &ins("(SELECT max(observation_number) + 1 FROM observation)", "1767243600, 5, -18000, '2024-02-29', 1, NULL, NULL, NULL, NULL, NULL, x'0100'"));
    println!("  stored typeof(captured_second) for text-literal insert: {}", q1(&c, "SELECT group_concat(DISTINCT typeof(captured_second)) FROM observation"));
    try_sql(&c, "UPDATE observation", "UPDATE observation SET offset_seconds = 0 WHERE observation_number = 1");
    try_sql(&c, "DELETE observation", "DELETE FROM observation");
    try_sql(&c, "add pattern to used profile", "INSERT INTO profile_pattern VALUES (1, 2, 'late.example')");
    try_sql(&c, "pattern gap", "INSERT INTO detection_profile VALUES (2, 1, 'both', x'00'); INSERT INTO profile_pattern VALUES (2, 1, 'gap.example')");
    try_sql(&c, "profile duplicate content via REPLACE", "INSERT OR REPLACE INTO detection_profile VALUES (3, 1, 'both', (SELECT content_key FROM detection_profile WHERE profile_id = 1))");
    try_sql(&c, "observation referencing profile lacking patterns", &format!("INSERT INTO detection_profile VALUES (4, 1, 'both', x'04'); {}", ins("(SELECT max(observation_number) + 1 FROM observation)", "1767243600, 5, -18000, '2026-01-01', 4, NULL, NULL, NULL, NULL, NULL, x'0100'")));
    try_sql(&c, "reservation first", "INSERT INTO backup_reservation VALUES (1, 1)");
    try_sql(&c, "reservation INSERT OR REPLACE back to 1", "INSERT OR REPLACE INTO backup_reservation VALUES (1, 1)");
    try_sql(&c, "reservation decrease", "UPDATE backup_reservation SET last_reserved = 0");
    try_sql(&c, "reservation +1", "UPDATE backup_reservation SET last_reserved = last_reserved + 1");
    try_sql(&c, "reservation to 2^63-1", "UPDATE backup_reservation SET last_reserved = 9223372036854775807");
    try_sql(&c, "reservation overflow +1", "UPDATE backup_reservation SET last_reserved = last_reserved + 1");
    try_sql(&c, "reservation delete", "DELETE FROM backup_reservation");
    try_sql(&c, "correction ok", "INSERT INTO manual_correction VALUES ('2026-03-02', 'in-person', 'offsite')");
    try_sql(&c, "correction empty reason", "INSERT INTO manual_correction VALUES ('2026-03-03', 'in-person', '')");
    try_sql(&c, "correction bad status", "INSERT INTO manual_correction VALUES ('2026-03-03', 'office', NULL)");
    try_sql(&c, "correction upsert replaces reason with NULL", "INSERT INTO manual_correction VALUES ('2026-03-02', 'remote', NULL) ON CONFLICT (correction_date) DO UPDATE SET status = excluded.status, reason = excluded.reason");
    println!("  correction now: {}", q1(&c, "SELECT status || '/' || coalesce(reason, 'NULL') FROM manual_correction WHERE correction_date = '2026-03-02'"));
    try_sql(&c, "holiday twice (DO NOTHING)", "INSERT INTO holiday VALUES ('2026-12-25') ON CONFLICT DO NOTHING; INSERT INTO holiday VALUES ('2026-12-25') ON CONFLICT DO NOTHING");
    try_sql(&c, "observation number 2^63-1", &ins("9223372036854775807", ok));
    try_sql(&c, "observation number max+1 overflow", &ins("(SELECT coalesce(max(observation_number), 0) + 1 FROM observation)", ok));
    try_sql(&c, "PRAGMA foreign_keys = OFF inside txn", "BEGIN; PRAGMA foreign_keys = OFF; COMMIT;");
    println!("  foreign_keys after in-txn OFF: {}", q1(&c, "PRAGMA foreign_keys"));
    try_sql(&c, "PRAGMA synchronous inside txn", "BEGIN; PRAGMA synchronous = FULL; COMMIT;");
    try_sql(&c, "PRAGMA user_version inside txn then ROLLBACK", "BEGIN; PRAGMA user_version = 77; ROLLBACK;");
    println!("  user_version after rollback: {}", q1(&c, "PRAGMA user_version"));
    c.set_db_config(rusqlite::config::DbConfig::SQLITE_DBCONFIG_DEFENSIVE, true).unwrap();
    try_sql(&c, "writable_schema edit under DEFENSIVE", "PRAGMA writable_schema = ON; UPDATE sqlite_schema SET sql = sql WHERE name = 'holiday'");
    let mut st = c.prepare("SELECT type || ':' || name FROM sqlite_schema ORDER BY type, name").unwrap();
    let r: Vec<String> = st.query_map([], |r| r.get(0)).unwrap().map(|x| x.unwrap()).collect();
    println!("schema rows ({}): {}", r.len(), r.join(" "));
    let sql: String = c.query_row("SELECT sql FROM sqlite_schema WHERE name = 'holiday'", [], |r| r.get(0)).unwrap();
    println!("stored sql text of holiday: {sql:?}");
}

fn fresh(dir: &str, name: &str) -> String {
    let p = format!("{dir}/{name}"); for s in ["", "-wal", "-shm", "-journal"] { let _ = std::fs::remove_file(format!("{p}{s}")); }
    let c = open(&p); c.execute_batch("CREATE TABLE t(x INTEGER) STRICT; INSERT INTO t VALUES (1);").unwrap(); drop(c); p
}
fn timed(c: &Connection, sql: &str) -> String {
    let t = std::time::Instant::now(); let r = c.query_row(sql, [], |r| r.get::<_, rusqlite::types::Value>(0));
    format!("{:?} after {:.0} ms", r.map_err(|e| e.to_string()), t.elapsed().as_secs_f64()*1e3)
}
fn timed_batch(c: &Connection, sql: &str) -> String {
    let t = std::time::Instant::now(); let r = c.execute_batch(sql);
    format!("{:?} after {:.0} ms", r.map_err(|e| e.to_string()), t.elapsed().as_secs_f64()*1e3)
}

pub fn locks(dir: &str) {
    use std::time::Duration;
    let p = fresh(dir, "x1.db"); let a = open(&p); let b = open(&p);
    println!("default busy_timeout after rusqlite open: {}", q1(&a, "PRAGMA busy_timeout"));
    b.execute_batch("BEGIN; SELECT * FROM t;").unwrap();
    println!("X1  switch while other holds SHARED (read txn), timeout 5000: {}", timed(&a, "PRAGMA journal_mode = WAL"));
    b.execute_batch("COMMIT").unwrap();
    a.busy_timeout(Duration::from_millis(0)).unwrap();
    b.execute_batch("BEGIN; SELECT * FROM t;").unwrap();
    println!("X1b same, timeout 0: {}", timed(&a, "PRAGMA journal_mode = WAL"));
    b.execute_batch("COMMIT").unwrap(); drop(a); drop(b);

    let p = fresh(dir, "x2.db"); let a = open(&p); let b = open(&p);
    b.execute_batch("BEGIN IMMEDIATE; INSERT INTO t VALUES (2);").unwrap();
    println!("X2  switch while other holds RESERVED (write txn), timeout 5000: {}", timed(&a, "PRAGMA journal_mode = WAL"));
    b.execute_batch("COMMIT").unwrap(); drop(a); drop(b);

    let p = fresh(dir, "x3.db"); let a = open(&p); let b = open(&p);
    b.query_row("SELECT count(*) FROM t", [], |_| Ok(())).unwrap();
    println!("X3  switch while other is open and idle: {}", timed(&a, "PRAGMA journal_mode = WAL"));
    println!("X3b the idle other then requests WAL: {}", timed(&b, "PRAGMA journal_mode = WAL"));
    drop(a); drop(b);

    let p = fresh(dir, "x4.db");
    let b = open(&p);
    b.execute_batch("BEGIN; SELECT * FROM t;").unwrap();
    let p2 = p.clone();
    let h = std::thread::spawn(move || { let a = open(&p2); timed(&a, "PRAGMA journal_mode = WAL") });
    std::thread::sleep(Duration::from_millis(300));
    println!("X4  B (holds SHARED) attempts a write while A waits for EXCLUSIVE: {}", timed_batch(&b, "INSERT INTO t VALUES (3)"));
    b.execute_batch("ROLLBACK").unwrap();
    println!("X4  A (switch) result: {}", h.join().unwrap());
    println!("X4  B then requests WAL: {}", timed(&b, "PRAGMA journal_mode = WAL"));
    drop(b);

    // two converters race: both hold SHARED via a read txn? cannot switch inside txn; emulate: B in read txn, A switching (waits), B commits and immediately switches.
    let p = fresh(dir, "x4r.db");
    let b = open(&p);
    b.execute_batch("BEGIN; SELECT * FROM t;").unwrap();
    let p2 = p.clone();
    let h = std::thread::spawn(move || { let a = open(&p2); timed(&a, "PRAGMA journal_mode = WAL") });
    std::thread::sleep(Duration::from_millis(300));
    b.execute_batch("COMMIT").unwrap();
    println!("X4r B switches right after A acquired its locks: {}", timed(&b, "PRAGMA journal_mode = WAL"));
    println!("X4r A: {}", h.join().unwrap());
    drop(b);

    let p = fresh(dir, "x5.db"); let a = open(&p); a.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(())).unwrap();
    let b = open(&p); b.execute_batch("BEGIN IMMEDIATE; INSERT INTO t VALUES (9);").unwrap();
    a.busy_timeout(Duration::from_millis(300)).unwrap();
    for i in 0..3 { println!("X5  attempt {i}: BEGIN IMMEDIATE while writer holds lock, timeout 300: {}", timed_batch(&a, "BEGIN IMMEDIATE")); }
    println!("X5  WAL reader while writer holds lock: {}", timed(&a, "SELECT count(*) FROM t"));
    b.execute_batch("COMMIT").unwrap();
    a.execute_batch("BEGIN; SELECT count(*) FROM t;").unwrap();
    b.execute_batch("INSERT INTO t VALUES (10)").unwrap();
    println!("X6  DEFERRED read-then-write after a concurrent commit: {}", timed_batch(&a, "INSERT INTO t VALUES (11)"));
    let _ = a.execute_batch("ROLLBACK");
    drop(a); drop(b);
    let ex = |s: &str| std::path::Path::new(&format!("{p}{s}")).exists();
    println!("X7  after closing all connections: -wal exists={} -shm exists={}", ex("-wal"), ex("-shm"));

    let p = fresh(dir, "x8.db"); let a = open(&p); a.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(())).unwrap();
    a.execute_batch("PRAGMA wal_autocheckpoint = 0; INSERT INTO t VALUES (42); PRAGMA user_version = 5;").unwrap();
    let cp = format!("{dir}/x8copy.db"); for s in ["", "-wal", "-shm"] { let _ = std::fs::remove_file(format!("{cp}{s}")); }
    std::fs::copy(&p, &cp).unwrap(); std::fs::copy(format!("{p}-wal"), format!("{cp}-wal")).unwrap();
    let mut hdr = [0u8; 100]; use std::io::Read; std::fs::File::open(&cp).unwrap().read_exact(&mut hdr).unwrap();
    println!("X8  copied main file header before open: user_version={} format bytes 18/19={}/{}", u32::from_be_bytes(hdr[60..64].try_into().unwrap()), hdr[18], hdr[19]);
    let c = open(&cp);
    println!("X8  after open, first query: user_version={} rows={}", q1(&c, "PRAGMA user_version"), q1(&c, "SELECT count(*) FROM t"));
    drop(c); drop(a);

    // synchronous FULL toggled around one transaction: confirm per-connection value
    let p = fresh(dir, "x9.db"); let a = open(&p); a.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(())).unwrap();
    a.execute_batch("PRAGMA synchronous = NORMAL").unwrap(); let b = open(&p);
    a.execute_batch("PRAGMA synchronous = FULL").unwrap();
    println!("X9  synchronous: a={} b={} (FULL=2, NORMAL=1)", q1(&a, "PRAGMA synchronous"), q1(&b, "PRAGMA synchronous"));
}

pub fn backup(src: &str, dir: &str) {
    use std::sync::{Arc, Mutex, atomic::{AtomicBool, AtomicI64, Ordering}};
    use std::time::{Duration, Instant};
    use std::io::Read;
    let stop = Arc::new(AtomicBool::new(false));
    let last_committed = Arc::new(AtomicI64::new(0));
    let (s2, lc2, src2) = (stop.clone(), last_committed.clone(), src.to_string());
    let writer = std::thread::spawn(move || {
        let mut c = open(&src2); c.execute_batch("PRAGMA synchronous = NORMAL").unwrap();
        let obs = crate::data::generate(100000, 1, 99); let mut n = 0;
        for o in obs.iter() { if s2.load(Ordering::Relaxed) { break; }
            let sec = o.sec + 2 * 31_536_000;
            let o2 = crate::data::Obs { sec, nanos: o.nanos, offset: o.offset, local_date: crate::data::local_date(sec, o.offset), failure: o.failure.clone(), snapshot: o.snapshot.clone(), matched: o.matched, profile_id: 1 };
            let tx = c.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate).unwrap(); let num = crate::insert_obs(&tx, 'B', &o2); tx.commit().unwrap(); lc2.store(num, Ordering::SeqCst); n += 1; }
        n });
    while last_committed.load(Ordering::SeqCst) == 0 { std::thread::sleep(Duration::from_millis(10)); } std::thread::sleep(Duration::from_millis(200));
    let dest = format!("{dir}/artifact.db"); for s in ["", "-journal", "-wal", "-shm"] { let _ = std::fs::remove_file(format!("{dest}{s}")); }
    let held = std::fs::OpenOptions::new().read(true).write(true).create_new(true).open(&dest).unwrap();
    let seen = Arc::new(Mutex::new(std::collections::BTreeSet::new()));
    let (s3, seen2, dir2) = (stop.clone(), seen.clone(), dir.to_string());
    let poll = std::thread::spawn(move || { while !s3.load(Ordering::Relaxed) { for e in std::fs::read_dir(&dir2).unwrap() { if let Ok(e) = e { let n = e.file_name().into_string().unwrap(); if n.starts_with("artifact.db") { seen2.lock().unwrap().insert(n); } } } } });
    let c = open(src); c.execute_batch("PRAGMA synchronous = NORMAL").unwrap();
    let before = last_committed.load(Ordering::SeqCst);
    let t = Instant::now();
    let r = c.execute("VACUUM INTO ?1", [&dest]);
    let el = t.elapsed();
    let after = last_committed.load(Ordering::SeqCst);
    std::thread::sleep(Duration::from_millis(100));
    stop.store(true, Ordering::Relaxed);
    let wrote = writer.join().unwrap(); poll.join().unwrap();
    println!("VACUUM INTO: {:?} in {:.0} ms; concurrent writer committed {wrote} samples in total; files seen beside destination during copy: {:?}", r.map_err(|e| e.to_string()), el.as_secs_f64()*1e3, seen.lock().unwrap());
    let size = held.metadata().unwrap().len();
    let mut hdr = [0u8; 100]; std::fs::File::open(&dest).unwrap().read_exact(&mut hdr).unwrap();
    println!("artifact size via the held creation handle={size} bytes; header bytes 18/19={}/{} application_id={:#x} user_version={}", hdr[18], hdr[19], u32::from_be_bytes(hdr[68..72].try_into().unwrap()), u32::from_be_bytes(hdr[60..64].try_into().unwrap()));
    drop(held);
    let a = Connection::open_with_flags(&dest, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX).unwrap();
    let t = Instant::now(); let ic = q1(&a, "PRAGMA integrity_check"); println!("artifact integrity_check: {ic} in {:.0} ms", t.elapsed().as_secs_f64()*1e3);
    let t = Instant::now(); let qc = q1(&a, "PRAGMA quick_check"); println!("artifact quick_check: {qc} in {:.0} ms", t.elapsed().as_secs_f64()*1e3);
    println!("artifact journal_mode={} max(number)={}; writer's last committed number when copy began={before}, when copy returned={after}", q1(&a, "PRAGMA journal_mode"), q1(&a, "SELECT max(observation_number) FROM observation"));
    let ss = |c: &Connection| -> Vec<(String, String, Option<String>)> { let mut st = c.prepare("SELECT type, name, sql FROM sqlite_schema ORDER BY name").unwrap(); st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap().map(|x| x.unwrap()).collect() };
    println!("artifact sqlite_schema (type, name, sql) identical to source: {}", ss(&a) == ss(&c));
    drop(a);
    println!("companion files after read-only open of artifact: {:?}", ["-wal", "-shm", "-journal"].iter().filter(|s| std::path::Path::new(&format!("{dest}{s}")).exists()).collect::<Vec<_>>());
    println!("VACUUM INTO existing non-empty file: {:?}", c.execute("VACUUM INTO ?1", [&dest]).map_err(|e| e.to_string()));
    let dest2 = format!("{dir}/artifact-api.db"); for s in ["", "-journal", "-wal", "-shm"] { let _ = std::fs::remove_file(format!("{dest2}{s}")); }
    std::fs::OpenOptions::new().write(true).create_new(true).open(&dest2).unwrap();
    let t = Instant::now(); c.backup("main", &dest2, None::<fn(rusqlite::backup::Progress)>).unwrap();
    let mut hdr = [0u8; 100]; std::fs::File::open(&dest2).unwrap().read_exact(&mut hdr).unwrap();
    println!("online backup API: {:.0} ms; header bytes 18/19={}/{}; size={}", t.elapsed().as_secs_f64()*1e3, hdr[18], hdr[19], std::fs::metadata(&dest2).unwrap().len());
    let a = Connection::open(&dest2).unwrap(); let jm = q1(&a, "PRAGMA journal_mode"); q1(&a, "SELECT count(*) FROM observation");
    println!("backup-API artifact: journal_mode on open = {jm}; -wal exists after one read = {}", std::path::Path::new(&format!("{dest2}-wal")).exists());
}
