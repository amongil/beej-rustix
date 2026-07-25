use rustix::io;

use rustix::net::{
    AddressFamily, SendFlags, SocketAddr, SocketType, acceptfrom, bind, listen, send, socket,
    sockopt,
};
use std::{
    net::IpAddr,
    os::fd::{AsFd, OwnedFd},
};

const BACKLOG: i32 = 10;
const PORT: u16 = 3490;
const LOCALHOST_IPADDR: IpAddr = IpAddr::V4(rustix::net::Ipv4Addr::new(127, 0, 0, 1));

#[tokio::main]
async fn main() {
    let s = socket(AddressFamily::INET, SocketType::STREAM, None).expect("socket failed");
    sockopt::set_socket_reuseaddr(s.as_fd(), true).expect("setsockopt failed");

    let addr = SocketAddr::new(LOCALHOST_IPADDR, PORT);
    bind(s.as_fd(), &addr).expect("bind failed");

    listen(s.as_fd(), BACKLOG).expect("listen failed");

    loop {
        println!("server: waiting for connections...");
        let (new_fd, their_addr) = acceptfrom(s.as_fd()).expect("accept failed");

        match their_addr {
            Some(addr) => println!(
                "server: got connection from {}",
                SocketAddr::try_from(addr).expect("invalid incoming socket address")
            ),
            None => println!("server: got connection from unknown address"),
        }

        serve_conn(new_fd)
            .await
            .expect("failed to serve connection");
    }
}

async fn serve_conn(fd: OwnedFd) -> io::Result<usize> {
    send(fd, "Hello, world!".as_bytes(), SendFlags::empty())
}
