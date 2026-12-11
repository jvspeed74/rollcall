use futures_executor::block_on;
use sqlx::sqlite::SqliteConnectOptions;
use sqlx::{Connection, Executor, SqliteConnection};
use std::sync::{Arc, Mutex};
use std::time::Duration;

fn main() {
    let dir = std::env::args().nth(1).unwrap();
    let path = std::path::Path::new(&dir).join("t.db");
    let _ = std::fs::remove_file(&path);
    let seen: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let s2 = seen.clone();
    let opts = SqliteConnectOptions::new()
        .filename(&path)
        .create_if_missing(true)
        .collation("probe", move |a: &str, b: &str| {
            *s2.lock().unwrap() = std::thread::current().name().map(str::to_owned);
            a.cmp(b)
        });
    block_on(async {
        // (a) no runtime feature, plain futures_executor::block_on
        let mut a = SqliteConnection::connect_with(&opts).await.unwrap();
        a.execute("CREATE TABLE t(x TEXT)").await.unwrap();
        // (b) which thread runs SQL
        a.execute("SELECT 'a' < 'b' COLLATE probe").await.unwrap();
        println!("main thread: {:?}; SQL ran on thread: {:?}",
            std::thread::current().name(), seen.lock().unwrap());
        // (c) dropped Transaction: is the write lock still held right after drop returns?
        let bopts = SqliteConnectOptions::new().filename(&path).busy_timeout(Duration::ZERO);
        let mut b = SqliteConnection::connect_with(&bopts).await.unwrap();
        let trials = 2000;
        let mut busy = 0;
        for _ in 0..trials {
            let mut tx = a.begin_with("BEGIN IMMEDIATE").await.unwrap();
            tx.execute("INSERT INTO t VALUES ('x')").await.unwrap();
            drop(tx); // queues ROLLBACK on the worker channel; returns immediately
            match b.execute("BEGIN IMMEDIATE").await {
                Ok(_) => { b.execute("ROLLBACK").await.unwrap(); }
                Err(e) => { busy += 1; let _ = e; }
            }
            a.execute("SELECT 1").await.unwrap(); // drains the queued ROLLBACK (FIFO)
        }
        println!("trials={trials} other-connection BEGIN IMMEDIATE got SQLITE_BUSY after drop(tx): {busy}");
        let n: (i64,) = sqlx::query_as("SELECT count(*) FROM t").fetch_one(&mut a).await.unwrap();
        println!("rows committed: {}", n.0);
        a.close().await.unwrap();
        b.close().await.unwrap();
    });
}
