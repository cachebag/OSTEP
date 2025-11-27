use std::{env::{self}, thread, time::Duration};

fn spin(s: u64) {
    thread::sleep(Duration::from_secs(s));
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("usage: cpu <string>\n");
        std::process::exit(1);
    }

    let s = &args[1];
    
    loop {
        spin(1);
        println!("{}", s);
    }
}


