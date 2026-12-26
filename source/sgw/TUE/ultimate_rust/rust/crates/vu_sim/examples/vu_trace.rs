// SPDX-License-Identifier: MPL-2.0
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 4 {
        eprintln!("usage: vu_trace SEED TICKS OUT [MODE]");
        std::process::exit(2);
    }
    let mode = a.get(4).map(String::as_str).unwrap_or("match");
    let mut f = std::io::BufWriter::new(std::fs::File::create(&a[3]).expect("out file"));
    vu_sim::match_::trace::run_trace(a[1].parse().unwrap(), a[2].parse().unwrap(), mode, &mut f).expect("write");
}
