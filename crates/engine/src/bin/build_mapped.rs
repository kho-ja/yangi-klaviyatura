//! Sinov uchun modelni xaritalanadigan indeksga aylantiradi.
fn main() -> std::io::Result<()> {
    let mut args = std::env::args_os().skip(1);
    let input = args.next().expect("model.bin");
    let output = args.next().expect("model.ykmm");
    let size = yangi_klaviyatura_engine::ngram::build_mapped(input.as_ref(), output.as_ref())?;
    println!("verified {size} bytes");
    Ok(())
}
