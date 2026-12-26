// SPDX-License-Identifier: MPL-2.0
use std::io::Write;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 6 {
        eprintln!("usage: vu_stage_trace KIND SEED HUMAN TICKS BIN_OUT");
        std::process::exit(2);
    }
    let mut f = std::io::BufWriter::new(std::fs::File::create(&a[5]).expect("out file"));
    f.write_all(b"VST1").unwrap();
    let (n, done, failed) = vu_sim::staged_trace::run(&a[1], a[2].parse().unwrap(), a[3].parse().unwrap(), a[4].parse().unwrap(), |_, rec| {
        f.write_all(&(rec.len() as u32).to_le_bytes()).unwrap();
        f.write_all(rec).unwrap();
    });
    println!("vu_stage_trace: {n} ticks, done {done}, failed '{failed}'");
}
