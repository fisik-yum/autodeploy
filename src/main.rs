use autodeploy::toposort;
use clap::Parser;
use log::info;
use std::path::Path;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short = 'i', long)]
    input: String,

    #[arg(
        long = "use-cached",
        default_value_t = false,
        help = "use cached repo (fails if nonexistent)"
    )]
    use_cached: bool,

    #[arg(
        short = 's',
        long,
        default_value_t = false,
        help = "execute a single task (optional)"
    )]
    single: bool,
    #[arg(
        short = 't',
        long,
        requires = "single",
        help = "task name to execute if single"
    )]
    task: Option<String>,
}

fn main() -> Result<(), autodeploy::Error> {
    colog::init();
    let args = Args::parse();
    let mut application = autodeploy::build_from_toml(Path::new(&args.input)).unwrap();
    application.execution_order = toposort::collect_edges(&application);
    if args.use_cached == false {
        info!("syncing {}", application.name);
        application.sync()?;
    } else {
        info!("using cached repository");
        // TODO: add check for cached repository
    }
    if args.single {
        application.execute_one(&args.task.unwrap().as_str())?
    } else {
        application.execute_all()?
    }
    Ok(())
}
