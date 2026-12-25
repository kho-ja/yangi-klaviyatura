//! Konvertatsiya lug‘atini o‘zgartirmasdan, takliflar uchun yagona yozuvdagi indeks quramiz.
use std::{collections::BTreeMap, io, path::PathBuf};
use yangi_klaviyatura_engine::lexicon::{MmapLexicon, load_word_list, write_binary_lexicon};
fn main() -> io::Result<()> {
    let dir = PathBuf::from(std::env::args_os().nth(1).expect("data"));
    let map = MmapLexicon::load(&dir.join("lexicon.bin"))?;
    let reject = load_word_list(&dir.join("english_reject.txt"))?;
    let mut entries = BTreeMap::<String, u64>::new();
    map.visit_prefix("", |w, n| {
        if (w.contains("sh") || w.contains("ch")) && reject.contains(w) {
            return;
        }
        let word = w.replace("sh", "ş").replace("ch", "ç");
        let slot = entries.entry(word).or_default();
        *slot = (*slot).max(n);
    });
    let dest = dir.join("suggestions.bin");
    write_binary_lexicon(&entries, &dest)?;
    let index = MmapLexicon::load(&dest)?;
    for (word, count) in &entries {
        if index.get(word) != Some(*count) {
            return Err(io::Error::other("Taklif indeksi mos emas"));
        }
    }
    println!("{} taklif", index.len());
    Ok(())
}
