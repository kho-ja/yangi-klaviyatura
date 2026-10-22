//! Kichik bigram LM (unigram backoff): train → save → load → score.
//!
//! Model ataylab KICHIK saqlanadi (maqsad ≤10 MB): `min_uni`/`min_bi`
//! chegiruvchi bilan. Format qo'lda: varint + delta-kodlash (prediktably
//! kichik fayl, tashqi kutubxonasiz).
//!
//! Probs: stupid-backoff uslubi:
//! - `P(w | prev)` bigram bor bo'lsa → `ln(c(prev,w) / c(prev))`
//! - aks holda → `ln(0.4) + ln(c(w) / total)`
//! - OOV → `ln(0.16 / (total * 10))` (eng past ball — nomzodlar solishtirishda
//!   doim bir xil, lekin hech qanday in-vocab so'zdan past).

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::Path;

const MAGIC: [u8; 4] = *b"YKNG";
const VERSION: u8 = 1;
const BACKOFF: f64 = 0.4;

/// Trening paytida hisoblagich (katta xotirada).
pub struct TrainCounter {
    pub words: Vec<String>,
    word_id: HashMap<String, u32>,
    pub uni: Vec<u64>,
    pub bi: HashMap<(u32, u32), u32>,
    /// Hisoblangan so'zlar soni (satrlar chegarasida bigram uziladi).
    pub total: u64,
}

impl Default for TrainCounter {
    fn default() -> Self {
        Self::new()
    }
}

impl TrainCounter {
    pub fn new() -> Self {
        Self {
            words: Vec::new(),
            word_id: HashMap::new(),
            uni: Vec::new(),
            bi: HashMap::new(),
            total: 0,
        }
    }

    /// Bir satr (yoki bir jumla) so'zlarini qabul qiladi — oldin unigram,
    /// keyin ichma-ich bigramlar; satr boshida prev yo'q (BOS).
    pub fn push_line(&mut self, tokens: &[String]) {
        let mut prev: Option<u32> = None;
        for t in tokens {
            let id = match self.word_id.get(t.as_str()) {
                Some(&id) => id,
                None => {
                    let id = self.words.len() as u32;
                    self.words.push(t.clone());
                    self.uni.push(0);
                    self.word_id.insert(t.clone(), id);
                    id
                }
            };
            self.uni[id as usize] += 1;
            self.total += 1;
            if let Some(p) = prev {
                *self.bi.entry((p, id)).or_insert(0) += 1;
            }
            prev = Some(id);
        }
    }

    /// Filtrlab saqlaydi: `min_uni` dan past unigramlar va ular bilan
    /// bog'liq bigramlar tashlanadi, `min_bi` dan past bigramlar tashlanadi.
    pub fn save(&self, path: &Path, min_uni: u64, min_bi: u32) -> std::io::Result<SaveStats> {
        let mut keep = vec![u32::MAX; self.words.len()];
        let mut n_keep = 0u64;
        for (i, &c) in self.uni.iter().enumerate() {
            if c >= min_uni {
                keep[i] = n_keep as u32;
                n_keep += 1;
            }
        }
        let mut pairs: Vec<(u32, u32, u32)> = Vec::new();
        for (&(p, c), &n) in &self.bi {
            let (np, nc) = (keep[p as usize], keep[c as usize]);
            if np != u32::MAX && nc != u32::MAX && n >= min_bi {
                pairs.push((np, nc, n));
            }
        }
        pairs.sort_unstable();

        let f = File::create(path)?;
        let mut w = BufWriter::with_capacity(1 << 20, f);
        w.write_all(&MAGIC)?;
        w.write_all(&[VERSION])?;
        put_varint(&mut w, self.total)?;
        put_varint(&mut w, min_uni)?;
        put_varint(&mut w, min_bi as u64)?;
        put_varint(&mut w, n_keep)?;
        for (i, id) in keep.iter().enumerate() {
            if *id == u32::MAX {
                continue;
            }
            let s = &self.words[i];
            put_varint(&mut w, s.len() as u64)?;
            w.write_all(s.as_bytes())?;
            put_varint(&mut w, self.uni[i])?;
        }
        put_varint(&mut w, pairs.len() as u64)?;
        let mut last_prev: Option<u32> = None;
        let mut last_cur = 0u32;
        for &(p, c, n) in &pairs {
            match last_prev {
                None => {
                    put_varint(&mut w, p as u64)?;
                    put_varint(&mut w, c as u64)?;
                }
                Some(lp) if p != lp => {
                    put_varint(&mut w, (p - lp) as u64)?;
                    put_varint(&mut w, c as u64)?;
                }
                Some(_) => {
                    put_varint(&mut w, 0)?;
                    put_varint(&mut w, (c - last_cur) as u64)?;
                }
            }
            put_varint(&mut w, n as u64)?;
            last_prev = Some(p);
            last_cur = c;
        }
        w.flush()?;
        Ok(SaveStats {
            vocab_kept: n_keep,
            bi_kept: pairs.len() as u64,
        })
    }
}

pub struct SaveStats {
    pub vocab_kept: u64,
    pub bi_kept: u64,
}

/// Yuklangan (yoki saqlangan) model.
pub struct NgramModel {
    pub total: u64,
    pub min_uni: u64,
    pub min_bi: u32,
    pub vocab: Vec<String>,
    pub word_id: HashMap<String, u32>,
    pub uni: Vec<u64>,
    pub bi: HashMap<(u32, u32), u32>,
}

impl NgramModel {
    pub fn load(path: &Path) -> std::io::Result<Self> {
        let f = File::open(path)?;
        let mut r = BufReader::with_capacity(1 << 20, f);
        let mut magic = [0u8; 4];
        r.read_exact(&mut magic)?;
        if magic != MAGIC {
            return Err(bad("bad magic"));
        }
        let mut ver = [0u8; 1];
        r.read_exact(&mut ver)?;
        if ver[0] != VERSION {
            return Err(bad("bad version"));
        }
        let total = get_varint(&mut r)?;
        let min_uni = get_varint(&mut r)?;
        let min_bi = get_varint(&mut r)? as u32;
        let n = get_varint(&mut r)?;
        let mut vocab: Vec<String> = Vec::new();
        let mut uni: Vec<u64> = Vec::new();
        let mut word_id: HashMap<String, u32> = HashMap::new();
        for i in 0..n {
            let len = get_varint(&mut r)? as usize;
            let mut buf = vec![0u8; len];
            r.read_exact(&mut buf)?;
            let s = String::from_utf8(buf).map_err(|e| bad(&e.to_string()))?;
            let c = get_varint(&mut r)?;
            word_id.insert(s.clone(), i as u32);
            vocab.push(s);
            uni.push(c);
        }
        let m = get_varint(&mut r)?;
        let mut bi: HashMap<(u32, u32), u32> = HashMap::with_capacity(m as usize);
        let mut last_prev: Option<u32> = None;
        let mut last_cur = 0u32;
        for _ in 0..m {
            let pd = get_varint(&mut r)?;
            let p = match last_prev {
                None => pd as u32,
                Some(lp) => (lp as u64 + pd) as u32,
            };
            let cd = get_varint(&mut r)?;
            let c = if last_prev.is_none() || pd != 0 {
                cd as u32
            } else {
                (last_cur as u64 + cd) as u32
            };
            if p as usize >= vocab.len() || c as usize >= vocab.len() {
                return Err(bad("bigram id out of range"));
            }
            let n = get_varint(&mut r)?;
            if n > u32::MAX as u64 {
                return Err(bad("count too large"));
            }
            bi.insert((p, c), n as u32);
            last_prev = Some(p);
            last_cur = c;
        }
        Ok(Self {
            total,
            min_uni,
            min_bi,
            vocab,
            word_id,
            uni,
            bi,
        })
    }

    pub fn id(&self, w: &str) -> Option<u32> {
        self.word_id.get(w).copied()
    }

    /// log P(w | prev). `w = None` → OOV floor.
    pub fn log_prob(&self, w: Option<u32>, prev: Option<u32>) -> f64 {
        let w = match w {
            Some(w) => w,
            None => return self.oov_floor(),
        };
        if let Some(p) = prev {
            if let Some(&c) = self.bi.get(&(p, w)) {
                let denom = self.uni[p as usize] as f64;
                if denom > 0.0 {
                    return (c as f64).ln() - denom.ln();
                }
            }
            // backoff: unigram
            return BACKOFF.ln() + self.unigram_log(w);
        }
        self.unigram_log(w)
    }

    fn unigram_log(&self, w: u32) -> f64 {
        let c = self.uni[w as usize] as f64;
        (c / self.total as f64).ln()
    }

    fn oov_floor(&self) -> f64 {
        (BACKOFF * BACKOFF / (self.total as f64 * 10.0)).ln()
    }
}

fn bad(msg: &str) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidData, msg)
}

fn put_varint<W: Write>(w: &mut W, mut v: u64) -> std::io::Result<()> {
    loop {
        let mut b = (v & 0x7f) as u8;
        v >>= 7;
        if v != 0 {
            b |= 0x80;
        }
        w.write_all(&[b])?;
        if v == 0 {
            return Ok(());
        }
    }
}

fn get_varint<R: Read>(r: &mut R) -> std::io::Result<u64> {
    let mut v: u64 = 0;
    let mut shift = 0u32;
    loop {
        let mut b = [0u8; 1];
        r.read_exact(&mut b)?;
        if shift > 63 {
            return Err(bad("varint overflow"));
        }
        v |= ((b[0] & 0x7f) as u64) << shift;
        if b[0] & 0x80 == 0 {
            return Ok(v);
        }
        shift += 7;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn varint_roundtrip() {
        let mut buf = Vec::new();
        for v in [0u64, 1, 127, 128, 300, 16384, u32::MAX as u64, u64::MAX] {
            put_varint(&mut buf, v).unwrap();
        }
        let mut cur = std::io::Cursor::new(buf);
        for v in [0u64, 1, 127, 128, 300, 16384, u32::MAX as u64, u64::MAX] {
            assert_eq!(get_varint(&mut cur).unwrap(), v);
        }
    }

    #[test]
    fn save_load_roundtrip() {
        let mut c = TrainCounter::new();
        c.push_line(&["men".to_string(), "o'qiyman".to_string(), "men".to_string()]);
        c.push_line(&["men".to_string(), "yozaman".to_string()]);
        let dir = std::env::temp_dir();
        let p = dir.join("yk_spike_test_model.bin");
        let stats = c.save(&p, 1, 1).unwrap();
        assert_eq!(stats.vocab_kept, 3); // men, o'qiyman, yozaman
        let m = NgramModel::load(&p).unwrap();
        assert_eq!(m.vocab.len(), 3);
        let men = m.id("men").unwrap();
        let oq = m.id("o'qiyman").unwrap();
        // men → o'qiyman bigram bor (bir marta, men 2 marta)
        let lp = m.log_prob(Some(oq), Some(men));
        let lp0 = m.log_prob(Some(oq), None);
        assert!(lp > lp0, "bigram should beat unigram backoff: {lp} vs {lp0}");
        // OOV eng past
        assert!(m.log_prob(None, None) < lp0);
        let _ = std::fs::remove_file(&p);
    }
}
