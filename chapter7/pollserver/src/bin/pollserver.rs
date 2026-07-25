use rustix::io;

use rustix::event::{PollFd, PollFlags, poll};
use rustix::net::{
    AddressFamily, RecvFlags, SendFlags, SocketAddr, SocketType, acceptfrom, bind, listen, recv,
    send, socket, sockopt,
};
use std::os::fd::{AsRawFd, RawFd};
use std::{
    iter::Chain,
    iter::Once,
    net::IpAddr,
    os::fd::{AsFd, OwnedFd},
    slice::Iter,
};

const BACKLOG: i32 = 10;
const PORT: u16 = 9034;
const MAXBUFLEN: usize = 256;
const LOCALHOST_IPADDR: IpAddr = IpAddr::V4(rustix::net::Ipv4Addr::new(127, 0, 0, 1));

struct Connections {
    listener: OwnedFd,
    clients: Vec<OwnedFd>,
}

impl Connections {
    fn len(&self) -> usize {
        1 + self.clients.len()
    }

    fn add_client(&mut self, client: OwnedFd) {
        self.clients.push(client);
    }

    fn remove_client(&mut self, client_fd: RawFd) {
        self.clients
            .retain(|client| client.as_raw_fd() != client_fd);
    }
}

impl<'a> IntoIterator for &'a Connections {
    type Item = &'a OwnedFd;
    type IntoIter = Chain<Once<&'a OwnedFd>, Iter<'a, OwnedFd>>;

    fn into_iter(self) -> Self::IntoIter {
        std::iter::once(&self.listener).chain(self.clients.iter())
    }
}

fn main() {
    let s = socket(AddressFamily::INET, SocketType::STREAM, None).expect("socket failed");
    sockopt::set_socket_reuseaddr(s.as_fd(), true).expect("setsockopt failed");

    let addr = SocketAddr::new(LOCALHOST_IPADDR, PORT);
    bind(s.as_fd(), &addr).expect("bind failed");

    listen(s.as_fd(), BACKLOG).expect("listen failed");

    let mut connections = Connections {
        listener: s,
        clients: Vec::new(),
    };

    println!("server: waiting for connections...");

    loop {
        let mut ready_fds: Vec<RawFd> = {
            // Do not need to call revents as poll are created on every loop iteration
            let mut poll_fds = create_poll_fds(&connections);

            poll(&mut poll_fds, None).expect("poll failed");

            poll_fds
                .iter()
                .filter(|poll_fd| poll_fd.revents().contains(PollFlags::IN))
                .map(|poll_fd| poll_fd.as_fd().as_raw_fd())
                .collect()
        };

        process_connections(&mut connections, &mut ready_fds)
            .expect("failed to process connections");
    }
}

fn create_poll_fds(connections: &Connections) -> Vec<PollFd<'_>> {
    let mut poll_fds = Vec::with_capacity(connections.len());

    for conn in connections {
        let poll_fd = PollFd::from_borrowed_fd(conn.as_fd(), PollFlags::IN);
        poll_fds.push(poll_fd);
    }

    poll_fds
}

fn process_connections(connections: &mut Connections, ready_polls: &Vec<RawFd>) -> io::Result<()> {
    for (_, poll_fd) in ready_polls.iter().enumerate() {
        if *poll_fd == connections.listener.as_raw_fd() {
            // Handle new connection
            let (new_fd, their_addr) =
                acceptfrom(connections.listener.as_fd()).expect("accept failed");

            match their_addr {
                Some(addr) => println!(
                    "pollserver: new connection from {} on socket {}",
                    SocketAddr::try_from(addr).expect("invalid incoming socket address"),
                    new_fd.as_raw_fd(),
                ),
                None => println!("pollserver: got connection from unknown address"),
            }

            connections.add_client(new_fd);
        } else {
            // Handle data from a client
            let mut buf = [0_u8; MAXBUFLEN];

            if let Some(client) = connections
                .clients
                .iter()
                .find(|client| client.as_raw_fd() == *poll_fd)
            {
                let (_, recv_bytes) = recv(client.as_fd(), &mut buf, RecvFlags::empty())?;

                if recv_bytes == 0 {
                    println!("pollserver: socket {} hung up", *poll_fd);
                    connections.remove_client(*poll_fd);
                } else {
                    let msg = std::str::from_utf8(&buf[..recv_bytes]);
                    match msg {
                        Ok(msg) => {
                            print!("pollserver: recv from fd {}: {}", *poll_fd, msg);

                            // Grab all other clients and send the message to them
                            for other_client in connections.clients.iter() {
                                if other_client.as_raw_fd() != *poll_fd {
                                    send(other_client.as_fd(), msg.as_bytes(), SendFlags::empty())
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

    Ok(())
}
