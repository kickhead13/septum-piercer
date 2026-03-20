mod fs;
use clap::Parser;

/// Septum Piercer. Chroot jail anything.
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// (Read-only) bind. Binds given directory from host to given container location.
    /// <BIND> should look like <HOST_LOCATION1>:<CONTAINER_LOCATION1>,<HOST_LOCATION2><CONTAINER_LOCATION2>,...,    
    #[arg(short, long)]
    bind: Option<String>,

    /// Read-only bind. (Same behaviour as for --bind/-b)
    #[arg(long)]
    ro_bind: Option<String>,

    /// Read-write bind. (Same behaviour as for --bind/-b)
    #[arg(long)]
    rw_bind: Option<String>,

    /// Read-write-execute bind. (Same behaviour as for --bind/-b)
    #[arg(long)]
    rwx_bind: Option<String>,

    /// Whether to run the entrypoint of the container detached or wait for it to finish.
    #[arg(short, long, default_value_t = false)]
    detached: bool,

    /// Print machine readable data.
    #[arg(short, long, default_value_t = false)]
    porcelain: bool,
    
    /// Print verbose logs.
    #[arg(short, long, default_value_t = false)]
    verbose: bool,

    /// Command to run in the container.
    #[arg(short = 'C', long)]
    command: String,
    
    /// Name of container. (If left empty a random container name will be provided.)
    #[arg(short,long)]
    name: Option<String>,
}

fn main() {
    let args = Args::parse();

    let mut container = if let Some(name) = args.name {
        fs::containers::SPContainer::new(&name)
    } else {
        fs::containers::SPContainer::create()
    };

    if args.detached {
        container.detach();
    }

    // Setting up mount on the container.
    // TODO: move this to some sort of macro
    if let Some(ro_binds) = args.ro_bind {
        for bind_pairs in ro_binds.split(",") {
            let (host_path, container_path) = (bind_pairs.split(":").collect::<Vec<&str>>()[0], bind_pairs.split(":").collect::<Vec<&str>>()[1]);
            container.ro_bind(host_path.to_string(), container_path.to_string());
        }
    }

    if let Some(binds) = args.bind {
        for bind_pairs in binds.split(",") {
            let (host_path, container_path) = (bind_pairs.split(":").collect::<Vec<&str>>()[0], bind_pairs.split(":").collect::<Vec<&str>>()[1]);
            container.ro_bind(host_path.to_string(), container_path.to_string());
        }
    }

    if let Some(rw_binds) = args.rw_bind {
        for bind_pairs in rw_binds.split(",") {
            let (host_path, container_path) = (bind_pairs.split(":").collect::<Vec<&str>>()[0], bind_pairs.split(":").collect::<Vec<&str>>()[1]);
            container.rw_bind(host_path.to_string(), container_path.to_string());
        }
    }
    
    if let Some(rwx_binds) = args.rwx_bind {
        for bind_pairs in rwx_binds.split(",") {
            let (host_path, container_path) = (bind_pairs.split(":").collect::<Vec<&str>>()[0], bind_pairs.split(":").collect::<Vec<&str>>()[1]);
            container.rwx_bind(host_path.to_string(), container_path.to_string());
        }
    }

    // Print statements before running the container
    // TODO: refactor this... probably use macros for a bunch of stuff
    //       also move verbose/porcelain to the container also?
    if ! args.verbose {
        println!("{}", container.get_name());
    } else if ! args.porcelain {
        println!("Container name:                  {}", container.get_name());
        println!("Container's location on host:    {}", container.get_container_path());
        println!("Container will run detached:     {}", container.get_detached());

        println!("Read-Only binds:");
        for (host_path, container_path) in container.get_ro_binds() {
            println!("                                 {} -> {}", host_path, container_path);
        }
        
        println!("Read-Write binds:");
        for (host_path, container_path) in container.get_rw_binds() {
            println!("                                 {} -> {}", host_path, container_path);
        }
        
        println!("Read-Write-Execute binds:");
        for (host_path, container_path) in container.get_rwx_binds() {
            println!("                                 {} -> {}", host_path, container_path);
        }
    } else if args.porcelain {
        println!(
            "{} {} {}",
            container.get_name(),
            container.get_container_path(),
            container.get_detached() as u32
        );
        let mut count = 0;
        for (host_path, container_path) in container.get_ro_binds() {
            if count > 0 {
                print!(" ");
            }
            print!("{}:{}", host_path, container_path);
            count += 1;
        }
        
        println!();
        count = 0;
        for (host_path, container_path) in container.get_rw_binds() {
            if count > 0 {
                print!(" ");
            }
            print!("{}:{}", host_path, container_path);
            count += 1;
        }

        count = 0;
        println!();
        for (host_path, container_path) in container.get_rwx_binds() {
            if count > 0 {
                print!(" ");
            }
            print!("{}:{}", host_path, container_path);
            count += 1;
        } 
    }

    // Mount and start the container
    if let Err(e) = container.mount_all() {
        eprintln!("{e}");
        std::process::exit(1);
    }
    // container.run(args.command)
}
 
