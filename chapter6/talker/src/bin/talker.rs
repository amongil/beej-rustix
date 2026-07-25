use std::{net::ToSocketAddrs, os::fd::AsFd};

use rustix::net::{AddressFamily, SendFlags, SocketType, sendto, socket};

const SERVERPORT: u16 = 4950;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        println!("usage: talker hostname message");
        std::process::exit(1);
    }

    let hostname = &args[1];
    let message = &args[2];

    match format!("{}:{}", hostname, SERVERPORT).to_socket_addrs() {
        Ok(addrs) => {
            for addr in addrs {
                let s =
                    socket(AddressFamily::INET6, SocketType::DGRAM, None).expect("socket failed");

                match sendto(s.as_fd(), message.as_bytes(), SendFlags::empty(), &addr) {
                    Ok(_) => {
                        println!("talker: sent '{}' bytes", message.as_bytes().len());
                        std::process::exit(0);
                    }
                    Err(e) => {
                        eprintln!("talker: sendto: {}", e)
                    }
                }
            }
        }
        Err(e) => {
            eprintln!("talker: error resolving hostname: {}", e);
            std::process::exit(1);
        }
    }
    eprintln!("talker: failed to create socket");
    std::process::exit(1);
}
