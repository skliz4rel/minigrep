use minigrep::Config;
use minigrep::run;
use std::env;
use std::process; //exit the program without panicing

fn main() {
    let args = env::args(); //This returns an iterator of command line arguments //.collect();

    let config = Config::parse_config(args).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {}", err); //This is going to print the to standard error stream
        process::exit(1);
    });

    println!("searching for Query ::: {}", config.query);
    //println!("In file {}", config.filename);

    if let Err(e) = run(&config) {
        eprintln!("Application Error: {}", e);
        process::exit(1);
    }
}
