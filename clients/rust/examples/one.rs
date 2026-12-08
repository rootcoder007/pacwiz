//! Start jarviz, run one line of R, stop: `cargo run --example one`
fn main() -> std::io::Result<()> {
    let mut j = jarviz::Client::start(false)?;
    println!("{}", j.run("cat(6 * 7)")?.text);
    Ok(())
}
