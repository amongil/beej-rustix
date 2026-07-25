use std::{net::ToSocketAddrs, os::fd::AsFd};

use rustix::net::{
    AddressFamily, SendFlags, SocketType, sendto, socket,
    sockopt::{self, set_socket_broadcast},
};

const SERVERPORT: u16 = 4950;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        println!("usage: broadcaster hostname message");
        std::process::exit(1);
    }

    let hostname = &args[1];
    let message = &args[2];

    match format!("{}:{}", hostname, SERVERPORT).to_socket_addrs() {
        Ok(addrs) => {
            for addr in addrs {
                let s =
                    socket(AddressFamily::INET6, SocketType::DGRAM, None).expect("socket failed");

                set_socket_broadcast(s.as_fd(), true).expect("setsockopt failed");

                match sendto(s.as_fd(), message.as_bytes(), SendFlags::empty(), &addr) {
                    Ok(_) => {
                        println!(
                            "broadcaster: sent '{}' bytes to {}",
                            message.as_bytes().len(),
                            addr,
                        );
                        std::process::exit(0);
                    }
                    Err(e) => {
                        eprintln!("broadcaster: sendto: {}", e)
                    }
                }
            }
        }
        Err(e) => {
            eprintln!("broadcaster: error resolving hostname: {}", e);
            std::process::exit(1);
        }
    }
    eprintln!("broadcaster: failed to create socket");
    std::process::exit(1);
}
