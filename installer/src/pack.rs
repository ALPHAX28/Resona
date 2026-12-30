mod common;

use std::path::PathBuf;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        anyhow::bail!("Usage: pack-payload <staging_dir> <out_pmpak>");
    }
    let src = PathBuf::from(&args[1]);
    let out = PathBuf::from(&args[2]);
    let (count, raw, packed) = common::pack_directory(&src, &out)?;
    println!(
        "Packed {count} files ({:.2} MB raw -> {:.2} MB compressed) to {}",
        raw as f64 / (1024.0 * 1024.0),
        packed as f64 / (1024.0 * 1024.0),
        out.display()
    );
    Ok(())
}
