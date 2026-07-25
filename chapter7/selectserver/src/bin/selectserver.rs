use rustix::event::{FdSetElement, FdSetIter, fd_set_bound, fd_set_insert, fd_set_remove, select};
use rustix::net::{
    AddressFamily, RecvFlags, SendFlags, SocketAddr, SocketType, acceptfrom, bind, listen, recv,
    send, socket, sockopt,
};
use std::os::fd::{AsRawFd, BorrowedFd, OwnedFd, RawFd};
use std::{net::IpAddr, os::fd::AsFd};

const BACKLOG: i32 = 10;
const PORT: u16 = 9034;
const LOCALHOST_IPADDR: IpAddr = IpAddr::V4(rustix::net::Ipv4Addr::new(127, 0, 0, 1));
const MAX_FDS: usize = 1000;
const MAXBUFLEN: usize = 256;

fn main() {
    // Get listener socket and set it up to accept connections
    let s = socket(AddressFamily::INET, SocketType::STREAM, None).expect("socket failed");
    sockopt::set_socket_reuseaddr(s.as_fd(), true).expect("setsockopt failed");

    let addr = SocketAddr::new(LOCALHOST_IPADDR, PORT);
    bind(s.as_fd(), &addr).expect("bind failed");

    listen(s.as_fd(), BACKLOG).expect("listen failed");

    // Add listener socket to the master FdSetElement
    let mut master = [FdSetElement::default(); MAX_FDS];

    // Cast master as mutable array and insert listener socket's raw fd into it
    fd_set_insert(&mut master, s.as_raw_fd());

    // Keep track of client fds separately, for broadcasting, and own it so that they get closed when stop the server, not before
    let mut clients: Vec<OwnedFd> = Vec::new();

    // Infinite select() loop
    loop {
        let mut read_fds = master;
        let nfds = fd_set_bound(&read_fds);
        unsafe {
            select(nfds, Some(&mut read_fds), None, None, None).expect("select failed");
        }

        // Iterate through the file descriptors to see which ones are ready for reading
        let fd_set_iter = FdSetIter::new(&read_fds);

        for fd in fd_set_iter {
            if fd == s.as_raw_fd() {
                // Handle new connection
                let (new_fd, their_addr) = acceptfrom(s.as_fd()).expect("accept failed");

                match their_addr {
                    Some(addr) => println!(
                        "selectserver: new connection from {} on socket {}",
                        SocketAddr::try_from(addr).expect("invalid incoming socket address"),
                        new_fd.as_raw_fd(),
                    ),
                    None => println!("selectserver: got connection from unknown address"),
                }

                fd_set_insert(&mut master, new_fd.as_raw_fd());
                clients.push(new_fd);
            } else {
                // Handle client data
                let mut buf = [0_u8; MAXBUFLEN];
                unsafe {
                    let borrowed = BorrowedFd::borrow_raw(fd);

                    let (_, recv_bytes) =
                        recv(borrowed, &mut buf, RecvFlags::empty()).expect("recv failed");

                    if recv_bytes == 0 {
                        println!("selectserver: socket {} hung up", fd);
                        fd_set_remove(&mut master, fd);
                        clients.retain(|c| c.as_raw_fd() != fd);
                    } else {
                        let msg = std::str::from_utf8(&buf[..recv_bytes]);
                        match msg {
                            Ok(msg) => {
                                print!("selectserver: recv from fd {}: {}", fd, msg);

                                // Grab all other clients and send the message to them
                                for other_client in clients.iter() {
                                    if other_client.as_raw_fd() != fd {
                                        send(
                                            other_client.as_fd(),
                                            msg.as_bytes(),
                                            SendFlags::empty(),
                                        )
                                        .expect("send failed");
                                    }
                                }
                            }
                            Err(_) => {
                                continue;
                            }
                        };
                    }
                }
            }
        }
    }
}
