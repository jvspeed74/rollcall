pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self { Rng(seed ^ 0x9E3779B97F4A7C15) }
    pub fn next(&mut self) -> u64 { let mut x = self.0; x ^= x << 13; x ^= x >> 7; x ^= x << 17; self.0 = x; x }
    pub fn range(&mut self, lo: u64, hi: u64) -> u64 { lo + self.next() % (hi - lo + 1) }
}

#[derive(Clone, PartialEq)]
pub struct Candidate { pub search: bool, pub value: Vec<u16> }
#[derive(Clone, PartialEq)]
pub struct Adapter { pub name: Vec<u16>, pub kind: Vec<u16>, pub candidates: Vec<Candidate>, pub addrs: Vec<u32> }
#[derive(Clone, PartialEq)]
pub struct Snapshot { pub adapters: Vec<Adapter> }

pub struct Obs {
    pub sec: i64, pub nanos: i64, pub offset: i64, pub local_date: String,
    pub failure: Option<(String, Option<i64>)>,
    pub snapshot: Option<Snapshot>,
    pub matched: Option<(i64, i64, i64)>,
    pub profile_id: i64,
}

fn text(r: &mut Rng, units_lo: u64, units_hi: u64) -> Vec<u16> {
    let n = r.range(units_lo, units_hi);
    (0..n).map(|_| (b'a' as u64 + r.range(0, 25)) as u16).collect()
}

// Sizes follow technical-proposal 15.3: 2-10 adapters; name and kind 8-64 bytes;
// 1-5 candidates of 8-64 bytes; 1-3 IPv4 addresses. Here "bytes" = UTF-16LE bytes (4-32 code units).
pub fn snapshot(r: &mut Rng) -> Snapshot {
    let na = r.range(2, 10);
    Snapshot { adapters: (0..na).map(|_| Adapter {
        name: text(r, 4, 32), kind: text(r, 4, 32),
        candidates: (0..r.range(1, 5)).map(|_| Candidate { search: r.range(0, 1) == 1, value: text(r, 4, 32) }).collect(),
        addrs: (0..r.range(1, 3)).map(|_| r.next() as u32).collect(),
    }).collect() }
}

fn put_var(out: &mut Vec<u8>, mut v: u64) { loop { let b = (v & 0x7f) as u8; v >>= 7; if v == 0 { out.push(b); break; } out.push(b | 0x80); } }
fn put_os(out: &mut Vec<u8>, s: &[u16]) { put_var(out, s.len() as u64); for u in s { out.extend_from_slice(&u.to_le_bytes()); } }

// Format 1: 0x01, varint adapter_count, per adapter: os name, os kind, varint ncand, (u8 source, os value)*, varint naddr, (u32 BE)*
pub fn encode(s: &Snapshot) -> Vec<u8> {
    let mut o = vec![1u8];
    put_var(&mut o, s.adapters.len() as u64);
    for a in &s.adapters {
        put_os(&mut o, &a.name); put_os(&mut o, &a.kind);
        put_var(&mut o, a.candidates.len() as u64);
        for c in &a.candidates { o.push(if c.search { 2 } else { 1 }); put_os(&mut o, &c.value); }
        put_var(&mut o, a.addrs.len() as u64);
        for ip in &a.addrs { o.extend_from_slice(&ip.to_be_bytes()); }
    }
    o
}

pub fn content_bytes(s: &Snapshot) -> usize {
    s.adapters.iter().map(|a| a.name.len()*2 + a.kind.len()*2 + a.candidates.iter().map(|c| 1 + c.value.len()*2).sum::<usize>() + a.addrs.len()*4).sum()
}

pub fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
    let yoe = (doe - doe/1460 + doe/36524 - doe/146096) / 365; let y = yoe + era * 400;
    let doy = doe - (365*yoe + yoe/4 - yoe/100); let mp = (5*doy + 2)/153;
    let d = doy - (153*mp+2)/5 + 1; let m = if mp < 10 { mp+3 } else { mp-9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}
pub fn local_date(sec: i64, offset: i64) -> String {
    let (y, m, d) = civil((sec + offset).div_euclid(86400));
    format!("{y:04}-{m:02}-{d:02}")
}

/// Generates `n` observations at 300 s cadence from 2026-01-01T05:00:00Z.
/// `run` = mean number of consecutive samples sharing one snapshot (1 = every snapshot distinct).
pub fn generate(n: usize, run: u64, seed: u64) -> Vec<Obs> {
    let mut r = Rng::new(seed);
    let mut cur = snapshot(&mut r);
    let base = 1_767_243_600i64; // 2026-01-01T05:00:00Z
    (0..n).map(|i| {
        let sec = base + 300 * i as i64;
        let nanos = (r.next() % 1_000_000_000) as i64;
        let offset = -18000;
        if run <= 1 || r.range(1, run) == 1 { cur = snapshot(&mut r); }
        let failed = r.range(1, 100) == 1;
        let (failure, snapshot, matched) = if failed {
            (Some(("adapters.enumerate".to_string(), Some(r.range(1, 20000) as i64))), None, None)
        } else {
            let m = if r.range(1, 10) <= 4 { Some((0, 0, 0)) } else { None };
            (None, Some(cur.clone()), m)
        };
        Obs { sec, nanos, offset, local_date: local_date(sec, offset), failure, snapshot, matched, profile_id: 1 }
    }).collect()
}
