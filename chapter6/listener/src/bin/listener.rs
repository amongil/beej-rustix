use rustix::net::{AddressFamily, RecvFlags, SocketAddr, SocketType, bind, recvfrom, socket};
use std::{net::IpAddr, os::fd::AsFd};

const MYPORT: u16 = 4950;
const MAXBUFLEN: usize = 100;
const LOCALHOST_IPADDR_V6: IpAddr = IpAddr::V6(rustix::net::Ipv6Addr::new(0, 0, 0, 0, 0, 0, 0, 1));

fn main() {
    let s = socket(AddressFamily::INET6, SocketType::DGRAM, None).expect("socket failed");

    let addr = SocketAddr::new(LOCALHOST_IPADDR_V6, MYPORT);
    bind(s.as_fd(), &addr).expect("bind failed");

    println!("listener: waiting to recvfrom...");

    let mut buf = [0_u8; MAXBUFLEN];
    match recvfrom(s.as_fd(), &mut buf, RecvFlags::empty()) {
        Ok(result) => {
            let recv_bytes = result.0;
            let recv_str = std::str::from_utf8(&buf[..recv_bytes]).unwrap();
            let their_addr = result.2;
            match their_addr {
                Some(addr) => println!(
                    "listener: got packet from {}",
                    SocketAddr::try_from(addr).expect("invalid incoming socket address")
                ),
                None => println!("listener: got packet from unknown address"),
            }
            println!("listener: packet is {} bytes long", recv_bytes);
            println!("listener: packet contains '{}'", recv_str);
        }
        Err(e) => {
            eprintln!("listener: recvfrom: {}", e)
        }
    }
}
