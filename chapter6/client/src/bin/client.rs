use std::{net::ToSocketAddrs, os::fd::AsFd};

use rustix::net::{AddressFamily, RecvFlags, SocketType, connect, recv, socket};

const PORT: u16 = 3490;
const MAX_DATA_SIZE: usize = 100;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        println!("usage: client hostname");
        std::process::exit(1);
    }

    let hostname = &args[1];

    match format!("{}:{}", hostname, PORT).to_socket_addrs() {
        Ok(addrs) => {
            for addr in addrs {
                let s =
                    socket(AddressFamily::INET, SocketType::STREAM, None).expect("socket failed");
                println!("client: attempting connection to {}", addr.ip());
                match connect(s.as_fd(), &addr) {
                    Ok(_) => {
                        println!("client: connected to {}", addr.ip());
                        let mut buf = [0_u8; MAX_DATA_SIZE];
                        match recv(s.as_fd(), &mut buf, RecvFlags::empty()) {
                            Ok(result) => {
                                let recv_bytes = result.0;
                                let recv_str = std::str::from_utf8(&buf[..recv_bytes]).unwrap();
                                println!("client: received '{}'", recv_str);
                            }
                            Err(e) => {
                                eprintln!("client: connect: {}", e)
                            }
                        }
                        std::process::exit(0);
                    }
                    Err(e) => {
                        eprintln!("client: connect: {}", e)
                    }
                }
            }
        }
        Err(e) => {
            eprintln!("Error resolving hostname: {}", e);
            std::process::exit(1);
        }
    }
    eprintln!("client: failed to connect");
    std::process::exit(1);
}
