use std::net::ToSocketAddrs;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        println!("usage: showip hostname");
        std::process::exit(1);
    }

    let hostname = &args[1];
    println!("IP addresses for {}:\n", hostname);

    match format!("{}:80", hostname).to_socket_addrs() {
        Ok(addrs) => {
            for addr in addrs {
                println!("  IP: {}", addr.ip());
            }
        }
        Err(e) => {
            eprintln!("Error resolving hostname: {}", e);
            std::process::exit(1);
        }
    }
}
