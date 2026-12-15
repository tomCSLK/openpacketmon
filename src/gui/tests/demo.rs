//! A made-up capture of one minute for the pictures in the README and the release notes: a laptop
//! at home that looks up names, opens TLS connections, downloads an update over HTTP, asks the
//! time and sees a printer announce itself. Names under `example` (RFC 2606), private addresses
//! and outside addresses of IANA and ICANN, who run those names (the addresses for documentation
//! of RFC 5737 would count as local in a file, without incoming traffic); nothing comes from a
//! real capture.

use std::path::Path;

use crate::dissect::tests::{client_hello, dns_query};

const LAPTOP: [u8; 4] = [192, 168, 1, 10];
const ROUTER: [u8; 4] = [192, 168, 1, 1];
const PRINTER: [u8; 4] = [192, 168, 1, 30];
const MDNS: [u8; 4] = [224, 0, 0, 251];
const TIME: [u8; 4] = [192, 0, 46, 8];

/// The start of the capture, 2026-12-14 09:30:00 UTC
const START: u64 = 1_797_240_600;

struct Capture {
    /// (microseconds since `START`, frame)
    packets: Vec<(u64, Vec<u8>)>,
}

fn mac(host: [u8; 4]) -> [u8; 6] {
    if host[0] == 224 {
        return [0x01, 0x00, 0x5e, 0x00, 0x00, 0xfb];
    }
    if host[0] == 192 && host[1] == 168 {
        [0x02, 0x1a, 0x2b, 0x3c, 0x4d, host[3]]
    } else {
        // everything outside goes through the router
        [0x02, 0x1a, 0x2b, 0x3c, 0x4d, 0x01]
    }
}

fn ip(protocol: u8, src: [u8; 4], dst: [u8; 4], body: &[u8], id: u16) -> Vec<u8> {
    let mut f = Vec::new();
    f.extend_from_slice(&mac(dst));
    f.extend_from_slice(&mac(src));
    f.extend_from_slice(&[0x08, 0x00]);
    let len = u16::try_from(20 + body.len()).unwrap();
    let ttl = if src[0] == 192 && src[1] == 168 {
        64
    } else {
        54
    };
    let mut header = vec![0x45, 0];
    header.extend_from_slice(&len.to_be_bytes());
    header.extend_from_slice(&id.to_be_bytes());
    header.extend_from_slice(&[0x40, 0, ttl, protocol, 0, 0]);
    header.extend_from_slice(&src);
    header.extend_from_slice(&dst);
    let sum = checksum(&header);
    header[10..12].copy_from_slice(&sum.to_be_bytes());
    f.extend(header);
    f.extend_from_slice(body);
    f
}

fn checksum(bytes: &[u8]) -> u16 {
    let mut sum = 0_u32;
    for pair in bytes.chunks(2) {
        sum += u32::from(u16::from_be_bytes([pair[0], *pair.get(1).unwrap_or(&0)]));
    }
    while sum > 0xffff {
        sum = (sum & 0xffff) + (sum >> 16);
    }
    !u16::try_from(sum).unwrap()
}

fn udp(src: [u8; 4], sport: u16, dst: [u8; 4], dport: u16, payload: &[u8], id: u16) -> Vec<u8> {
    let mut body = Vec::new();
    body.extend_from_slice(&sport.to_be_bytes());
    body.extend_from_slice(&dport.to_be_bytes());
    body.extend_from_slice(&u16::try_from(8 + payload.len()).unwrap().to_be_bytes());
    body.extend_from_slice(&[0, 0]);
    body.extend_from_slice(payload);
    ip(17, src, dst, &body, id)
}

const SYN: u8 = 0x02;
const ACK: u8 = 0x10;
const PSH_ACK: u8 = 0x18;
const FIN_ACK: u8 = 0x11;

/// One TCP connection, with the sequence numbers of both sides
struct Tcp {
    client: ([u8; 4], u16),
    server: ([u8; 4], u16),
    next: [u32; 2],
    id: u16,
}

impl Tcp {
    fn new(client: ([u8; 4], u16), server: ([u8; 4], u16)) -> Self {
        let seed = u32::from(client.1) * 7_919;
        Self {
            client,
            server,
            next: [seed, seed.wrapping_mul(31).wrapping_add(17)],
            id: client.1,
        }
    }

    /// A segment from the client (`up`) or the server; `again` sends the last one once more
    fn segment(&mut self, up: bool, flags: u8, payload: &[u8]) -> Vec<u8> {
        let (side, other) = if up { (0, 1) } else { (1, 0) };
        let ((src, sport), (dst, dport)) = if up {
            (self.client, self.server)
        } else {
            (self.server, self.client)
        };
        let mut body = Vec::new();
        body.extend_from_slice(&sport.to_be_bytes());
        body.extend_from_slice(&dport.to_be_bytes());
        body.extend_from_slice(&self.next[side].to_be_bytes());
        let ack = if flags & ACK == 0 {
            0
        } else {
            self.next[other]
        };
        body.extend_from_slice(&ack.to_be_bytes());
        body.extend_from_slice(&[0x50, flags]);
        let window: u16 = if up { 64_240 } else { 65_160 };
        body.extend_from_slice(&window.to_be_bytes());
        body.extend_from_slice(&[0, 0, 0, 0]);
        body.extend_from_slice(payload);
        let length = u32::try_from(payload.len()).unwrap() + u32::from(flags & (SYN | 0x01) != 0);
        self.next[side] = self.next[side].wrapping_add(length);
        self.id = self.id.wrapping_add(1);
        ip(6, src, dst, &body, self.id)
    }
}

impl Capture {
    fn add(&mut self, at: u64, frame: Vec<u8>) {
        self.packets.push((at, frame));
    }

    /// A lookup of the router with its answer
    fn dns(&mut self, at: u64, id: u16, name: &str, answer: [u8; 4]) {
        let query = dns_query(id, 0x0100, name, 1, 1);
        let mut response = dns_query(id, 0x8180, name, 1, 1);
        response[7] = 1;
        response.extend_from_slice(&[0xc0, 0x0c, 0, 1, 0, 1, 0, 0, 0x0e, 0x10, 0, 4]);
        response.extend_from_slice(&answer);
        let port = 50_000 + id % 10_000;
        self.add(at, udp(LAPTOP, port, ROUTER, 53, &query, id));
        self.add(
            at + 9_000 + u64::from(id % 7) * 800,
            udp(ROUTER, 53, LAPTOP, port, &response, id),
        );
    }

    /// A TLS connection: handshake, Client Hello, and then `bytes` from the server in segments of
    /// 1,448 bytes spread over the seconds given
    fn tls(&mut self, at: u64, port: u16, server: [u8; 4], name: &str, seconds: &[(u64, usize)]) {
        let mut tcp = Tcp::new((LAPTOP, port), (server, 443));
        let rtt = 18_000 + u64::from(server[3]) * 90;
        self.add(at, tcp.segment(true, SYN, &[]));
        self.add(at + rtt, tcp.segment(false, SYN | ACK, &[]));
        self.add(at + rtt + 120, tcp.segment(true, ACK, &[]));
        self.add(
            at + rtt + 300,
            tcp.segment(true, PSH_ACK, &client_hello(name, 0)),
        );
        let mut hello = vec![22, 3, 3, 0, 90, 2, 0, 0, 86, 3, 3];
        hello.resize(95, 0x3c);
        self.add(at + 2 * rtt + 400, tcp.segment(false, PSH_ACK, &hello));
        self.add(at + 2 * rtt + 600, tcp.segment(true, ACK, &[]));
        let mut t = at + 2 * rtt + 2_000;
        for &(second, bytes) in seconds {
            t = t.max(second * 1_000_000 + u64::from(port % 97) * 1_000);
            let segments = bytes / 1_448 + 1;
            let gap = 900_000 / segments as u64;
            for k in 0..segments {
                let mut data = vec![23, 3, 3];
                data.resize(1_448, (k % 251) as u8);
                self.add(t, tcp.segment(false, PSH_ACK, &data));
                if k % 2 == 1 {
                    self.add(t + 300, tcp.segment(true, ACK, &[]));
                }
                t += gap;
            }
            // a request now and then
            let mut request = vec![23, 3, 3, 0, 60];
            request.resize(65, 0x71);
            self.add(t, tcp.segment(true, PSH_ACK, &request));
        }
        self.add(t + 40_000, tcp.segment(true, FIN_ACK, &[]));
        self.add(t + 40_000 + rtt, tcp.segment(false, FIN_ACK, &[]));
        self.add(t + 40_200 + rtt, tcp.segment(true, ACK, &[]));
    }

    /// A download over plain HTTP, with one segment lost and sent again
    fn http(&mut self, at: u64, server: [u8; 4]) {
        let mut tcp = Tcp::new((LAPTOP, 51_514), (server, 80));
        let rtt = 31_000;
        self.add(at, tcp.segment(true, SYN, &[]));
        self.add(at + rtt, tcp.segment(false, SYN | ACK, &[]));
        self.add(at + rtt + 150, tcp.segment(true, ACK, &[]));
        let request = b"GET /releases/tool-2.4.1.tar.gz HTTP/1.1\r\nHost: downloads.example.org\r\nUser-Agent: curl/8.11.1\r\nAccept: */*\r\n\r\n";
        self.add(at + rtt + 400, tcp.segment(true, PSH_ACK, request));
        let mut head = b"HTTP/1.1 200 OK\r\nContent-Type: application/gzip\r\nContent-Length: 2840000\r\nServer: nginx\r\n\r\n".to_vec();
        head.resize(1_448, 0x1f);
        let mut t = at + 2 * rtt + 600;
        self.add(t, tcp.segment(false, PSH_ACK, &head));
        for k in 0..1_200_u32 {
            t += 6_500 + u64::from(k % 5) * 700;
            let data = vec![(k % 255) as u8; 1_448];
            if k == 420 {
                // lost on the way, and sent again after the timeout
                let lost = tcp.next[1];
                let _ = tcp.segment(false, ACK, &data);
                let next = tcp.next[1];
                tcp.next[1] = lost;
                self.add(t + 210_000, tcp.segment(false, ACK, &data));
                tcp.next[1] = next;
                continue;
            }
            self.add(t, tcp.segment(false, ACK, &data));
            if k % 2 == 1 {
                self.add(t + 200, tcp.segment(true, ACK, &[]));
            }
        }
        self.add(t + 1_000, tcp.segment(true, FIN_ACK, &[]));
        self.add(t + 1_000 + rtt, tcp.segment(false, FIN_ACK, &[]));
        self.add(t + 1_200 + rtt, tcp.segment(true, ACK, &[]));
    }

    fn ntp(&mut self, at: u64) {
        let mut ask = vec![0x23];
        ask.resize(48, 0);
        let mut answer = vec![0x24, 2, 0, 0xe9];
        answer.resize(48, 0x5d);
        self.add(at, udp(LAPTOP, 123, TIME, 123, &ask, 7));
        self.add(at + 24_000, udp(TIME, 123, LAPTOP, 123, &answer, 8));
    }

    fn mdns(&mut self, at: u64, id: u16) {
        let announce = dns_query(0, 0x8400, "_ipp._tcp.local", 12, 1);
        self.add(at, udp(PRINTER, 5353, MDNS, 5353, &announce, id));
    }
}

/// Writes the capture as a PCAP file with microseconds; the number of the packet with the Client
/// Hello to www.example.com
pub(super) fn write(path: &Path) -> u64 {
    let mut capture = Capture {
        packets: Vec::new(),
    };
    let www = [93, 184, 216, 34];
    let cdn = [93, 184, 215, 14];
    let mail = [192, 0, 43, 10];
    let api = [192, 0, 43, 20];
    let downloads = [192, 0, 32, 8];
    capture.dns(200_000, 0x1a01, "www.example.com", www);
    capture.dns(260_000, 0x1a02, "cdn.example.net", cdn);
    capture.tls(
        320_000,
        52_301,
        www,
        "www.example.com",
        &[(1, 40_000), (2, 12_000), (9, 8_000)],
    );
    capture.tls(
        410_000,
        52_302,
        cdn,
        "cdn.example.net",
        &[(1, 180_000), (2, 260_000), (3, 90_000), (14, 60_000)],
    );
    capture.dns(4_100_000, 0x1a03, "mail.example.com", mail);
    for minute in 0..12 {
        capture.tls(
            4_200_000 + minute * 4_700_000,
            52_310 + u16::try_from(minute).unwrap(),
            mail,
            "mail.example.com",
            &[(5 + minute * 4, 4_000)],
        );
    }
    capture.dns(7_800_000, 0x1a04, "api.example.com", api);
    capture.tls(
        7_900_000,
        52_330,
        api,
        "api.example.com",
        &[(8, 20_000), (21, 30_000), (38, 25_000), (51, 18_000)],
    );
    capture.ntp(11_000_000);
    capture.dns(17_900_000, 0x1a05, "downloads.example.org", downloads);
    capture.http(18_000_000, downloads);
    capture.dns(33_000_000, 0x1a06, "video.example.net", cdn);
    capture.tls(
        33_100_000,
        52_340,
        cdn,
        "video.example.net",
        &(34..56)
            .map(|s| (s, 120_000 + (s as usize % 5) * 40_000))
            .collect::<Vec<_>>(),
    );
    for k in 0..6 {
        capture.mdns(2_500_000 + k * 10_000_000, 900 + u16::try_from(k).unwrap());
    }
    capture.packets.sort_by_key(|(at, _)| *at);

    let mut out = Vec::new();
    out.extend_from_slice(&0xa1b2_c3d4_u32.to_le_bytes());
    out.extend_from_slice(&2_u16.to_le_bytes());
    out.extend_from_slice(&4_u16.to_le_bytes());
    out.extend_from_slice(&[0; 8]);
    out.extend_from_slice(&65_535_u32.to_le_bytes());
    out.extend_from_slice(&1_u32.to_le_bytes());
    for (at, data) in &capture.packets {
        let len = u32::try_from(data.len()).unwrap();
        out.extend_from_slice(&u32::try_from(START + at / 1_000_000).unwrap().to_le_bytes());
        out.extend_from_slice(&u32::try_from(at % 1_000_000).unwrap().to_le_bytes());
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(data);
    }
    std::fs::write(path, out).unwrap();
    let hello = capture
        .packets
        .iter()
        .position(|(_, f)| f.len() > 120 && f.windows(15).any(|w| w == b"www.example.com"))
        .unwrap();
    hello as u64 + 1
}
