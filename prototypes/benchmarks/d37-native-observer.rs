// D-37 bounded ordered observer: independent native implementation.
// Wire: ASCII hex packet|history|terminal -> ok|index,key,previous,value;... or err.
use std::io::{self, BufRead, Write};
fn hex(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 || s.len() > 1030 {
        return None;
    }
    s.as_bytes()
        .chunks_exact(2)
        .map(|x| {
            let a = (x[0] as char).to_digit(16)?;
            let b = (x[1] as char).to_digit(16)?;
            Some((a * 16 + b) as u8)
        })
        .collect()
}
fn replay(line: &str) -> Option<String> {
    let v: Vec<_> = line.split('|').collect();
    if v.len() != 3 {
        return None;
    }
    let p = hex(v[0])?;
    let h = hex(v[1])?;
    let t = hex(v[2])?;
    let n = *p.first()? as usize;
    if n > 128
        || p.len() != 1 + 4 * n
        || h.first() != Some(&3)
        || h.len() != 1 + 3 * n
        || t.first() != Some(&2)
        || t.len() > 385
    {
        return None;
    }
    let mut seen = [false; 128];
    for e in p[1..].chunks_exact(4) {
        let k = e[0] as usize;
        if k >= n || seen[k] || e[1..] != h[1 + 3 * k..4 + 3 * k] {
            return None;
        }
        seen[k] = true;
    }
    let mut current: Vec<(u8, u16)> = Vec::new();
    let mut rows = Vec::new();
    for (i, e) in h[1..].chunks_exact(3).enumerate() {
        let k = e[0];
        let val = u16::from_le_bytes([e[1], e[2]]);
        let prev = current
            .iter()
            .position(|(key, _)| *key == k)
            .map(|i| current.remove(i).1);
        if val != 65535 {
            current.push((k, val))
        }
        rows.push(format!(
            "{},{},{},{}",
            i,
            k,
            prev.map_or("-".to_string(), |x| x.to_string()),
            val
        ));
    }
    let mut expected = vec![2];
    for (k, v) in current {
        expected.push(k);
        expected.extend(v.to_le_bytes());
    }
    if t != expected {
        return None;
    }
    Some(format!("ok|{}", rows.join(";")))
}
fn main() -> io::Result<()> {
    let stdout = io::stdout();
    let mut out = stdout.lock();
    for l in io::stdin().lock().lines() {
        let l = l?;
        let result = replay(&l).unwrap_or_else(|| "err".to_string());
        writeln!(out, "{result}")?;
        out.flush()?;
    }
    Ok(())
}
