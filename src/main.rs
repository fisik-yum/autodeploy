use clap::Parser;
use log::info;
use std::path::Path;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    input: String,
}

fn main() {
    colog::init();
    let args = Args::parse();
    let mut application = autodeploy::read_application_config(Path::new(&args.input)).unwrap();
    info!("syncing");
    application.sync();
    info!("executing");
    application.execute_all();
}
