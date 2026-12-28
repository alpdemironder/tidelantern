//! Friends on the same network: the raft's owner listens, the others connect, and each message is one
//! line of JSON. A raft is found by asking the whole network once in a while. What the messages say is
//! `coop`'s business, and nothing that arrives is trusted.
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::{atomic::{AtomicBool, Ordering::Relaxed}, mpsc::{sync_channel, SyncSender}, Arc, Mutex};
use std::time::Duration;

const PORT: u16 = 47815;
const ASK: &[u8] = b"tidelantern 1?";
const LONGEST: usize = 16384;
const LINES: usize = 6;
pub enum News { Said(String, String), Gone(String) }
#[derive(Default)]
struct Shared { stop: AtomicBool, lost: AtomicBool, open: AtomicBool, news: Mutex<Vec<News>>, lines: Mutex<Vec<(String, SyncSender<Arc<str>>)>> }
pub struct Lan { s: Arc<Shared>, pub addr: String }
fn hold<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }
/// This machine's address on its network. Nothing is sent.
fn own() -> Option<Ipv4Addr> {
    ["192.168.1.1:9", "10.0.0.1:9", "8.8.8.8:9"].iter().find_map(|to| {
        let u = UdpSocket::bind("0.0.0.0:0").ok()?;
        u.connect(to).ok()?;
        match u.local_addr().ok()?.ip() { IpAddr::V4(a) if a.is_private() || a.is_link_local() => Some(a), _ => None }
    })
}
/// Reads and writes one connection until either end closes it.
fn talk(s: Arc<Shared>, c: TcpStream, who: String) {
    let _ = c.set_nodelay(true);
    let _ = c.set_read_timeout(Some(Duration::from_millis(400)));
    let _ = c.set_write_timeout(Some(Duration::from_secs(4)));
    let Ok(mut w) = c.try_clone() else { return };
    let (tx, rx) = sync_channel::<Arc<str>>(6);
    hold(&s.lines).push((who.clone(), tx));
    std::thread::spawn(move || { for m in rx { if w.write_all(m.as_bytes()).is_err() { break; } } let _ = w.shutdown(std::net::Shutdown::Both); });
    let (mut r, mut buf, mut part) = (c, Vec::<u8>::new(), [0u8; 4096]);
    while !s.stop.load(Relaxed) {
        match r.read(&mut part) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend(&part[..n]);
                while let Some(k) = buf.iter().position(|b| *b == b'\n') {
                    let line: Vec<u8> = buf.drain(..=k).collect();
                    let mut news = hold(&s.news);
                    // Nobody is reading: old news is worth nothing.
                    if news.len() > 200 { news.clear(); }
                    if let Ok(t) = std::str::from_utf8(&line[..k]) { news.push(News::Said(who.clone(), t.to_string())); }
                }
                if buf.len() > LONGEST { break; }
            }
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut | std::io::ErrorKind::Interrupted) => {}
            Err(_) => break,
        }
    }
    hold(&s.lines).retain(|l| l.0 != who);
    hold(&s.news).push(News::Gone(who));
    let _ = r.shutdown(std::net::Shutdown::Both);
}
impl Lan {
    pub fn host(name: &str) -> std::io::Result<Lan> {
        let l = TcpListener::bind((Ipv4Addr::UNSPECIFIED, PORT)).or_else(|_| TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0)))?;
        l.set_nonblocking(true)?;
        let port = l.local_addr()?.port();
        let s = Arc::new(Shared::default());
        s.open.store(true, Relaxed);
        let q = s.clone();
        std::thread::spawn(move || {
            let mut n = 0u32;
            while !q.stop.load(Relaxed) {
                match l.accept() {
                    Ok((c, from)) => {
                        // Only neighbours, and only a few.
                        let near = match from.ip() { IpAddr::V4(a) => a.is_private() || a.is_loopback() || a.is_link_local(), _ => false };
                        if !near || hold(&q.lines).len() >= LINES || c.set_nonblocking(false).is_err() { continue; }
                        n += 1;
                        let (q, who) = (q.clone(), format!("{from}/{n}"));
                        std::thread::spawn(move || talk(q, c, who));
                    }
                    Err(_) => std::thread::sleep(Duration::from_millis(60)),
                }
            }
        });
        // Answers those who ask what is open.
        if let Ok(u) = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, PORT)) {
            let _ = u.set_read_timeout(Some(Duration::from_millis(400)));
            let (q, answer) = (s.clone(), serde_json::json!({ "tide": 1, "name": name, "port": port }).to_string());
            std::thread::spawn(move || {
                let mut b = [0u8; 64];
                while !q.stop.load(Relaxed) { if let Ok((n, from)) = u.recv_from(&mut b) { if &b[..n] == ASK { let _ = u.send_to(answer.as_bytes(), from); } } }
            });
        }
        let ip = own().map(|a| a.to_string()).unwrap_or_default();
        Ok(Lan { s, addr: if port == PORT || ip.is_empty() { ip } else { format!("{ip}:{port}") } })
    }
    pub fn join(to: &str) -> Lan {
        let s = Arc::new(Shared::default());
        let at = to.trim().parse::<SocketAddr>().ok().or_else(|| to.trim().parse::<IpAddr>().ok().map(|a| SocketAddr::new(a, PORT)));
        let q = s.clone();
        std::thread::spawn(move || {
            if let Some(c) = at.and_then(|a| TcpStream::connect_timeout(&a, Duration::from_secs(5)).ok()) { q.open.store(true, Relaxed); talk(q.clone(), c, "host".into()); }
            q.lost.store(true, Relaxed);
        });
        Lan { s, addr: to.into() }
    }
    /// To everyone connected. Whoever cannot keep up misses some.
    pub fn send(&self, m: &str) { let m: Arc<str> = format!("{m}\n").into(); for l in hold(&self.s.lines).iter() { let _ = l.1.try_send(m.clone()); } }
    pub fn news(&self) -> Vec<News> { std::mem::take(&mut *hold(&self.s.news)) }
    pub fn state(&self) -> &'static str { if self.s.lost.load(Relaxed) { "lost" } else if self.s.open.load(Relaxed) { "open" } else { "wait" } }
}
impl Drop for Lan { fn drop(&mut self) { self.s.stop.store(true, Relaxed); hold(&self.s.lines).clear(); } }

/// Asks round the network for open rafts, for as long as it is kept.
pub struct Finder { stop: Arc<AtomicBool>, found: Arc<Mutex<Vec<(String, String, u8)>>> }
impl Finder {
    pub fn new() -> Finder {
        let f = Finder { stop: Default::default(), found: Default::default() };
        let (stop, found) = (f.stop.clone(), f.found.clone());
        std::thread::spawn(move || {
            let Ok(u) = UdpSocket::bind("0.0.0.0:0") else { return };
            let _ = u.set_broadcast(true);
            let _ = u.set_read_timeout(Some(Duration::from_millis(150)));
            let mut b = [0u8; 512];
            while !stop.load(Relaxed) {
                let mut to = vec![Ipv4Addr::BROADCAST, Ipv4Addr::LOCALHOST];
                if let Some(a) = own() { let o = a.octets(); to.push(Ipv4Addr::new(o[0], o[1], o[2], 255)); }
                for a in to { let _ = u.send_to(ASK, (a, PORT)); }
                for x in hold(&found).iter_mut() { x.2 = x.2.saturating_sub(1); }
                for _ in 0..6 {
                    let Ok((n, from)) = u.recv_from(&mut b) else { continue };
                    let Ok(v) = serde_json::from_slice::<serde_json::Value>(&b[..n]) else { continue };
                    if v["tide"] != 1 { continue; }
                    let (name, port) = (crate::world::coop::plain(v["name"].as_str().unwrap_or(""), 16), v["port"].as_u64().unwrap_or(0) as u16);
                    let at = SocketAddr::new(from.ip(), port).to_string();
                    let mut l = hold(&found);
                    l.retain(|x| x.1 != at);
                    if l.len() < 12 { l.push((name, at, 4)); }
                }
                let mut l = hold(&found);
                l.retain(|x| x.2 > 0);
                l.sort();
            }
        });
        f
    }
    pub fn list(&self) -> Vec<(String, String)> { hold(&self.found).iter().map(|x| (x.0.clone(), x.1.clone())).collect() }
}
impl Default for Finder { fn default() -> Self { Self::new() } }
impl Drop for Finder { fn drop(&mut self) { self.stop.store(true, Relaxed); } }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Input, World};
    const DT: f32 = 1.0 / 60.0;
    #[test]
    fn a_raft_is_found_and_boarded() {
        let host = Lan::host("Ada").unwrap();
        let find = Finder::new();
        let wait = |ok: &mut dyn FnMut() -> bool| (0..200).any(|_| { std::thread::sleep(Duration::from_millis(25)); ok() });
        let mut at = String::new();
        assert!(wait(&mut || { if let Some(x) = find.list().iter().find(|x| x.0 == "Ada") { at = x.1.clone(); } !at.is_empty() }), "not found");
        // The build machine may sit on a public address, which a host turns away.
        let guest = Lan::join(&format!("127.0.0.1:{}", at.rsplit(':').next().unwrap()));
        let (mut a, mut b) = (World::new(3), World::visit("Bo", "", "bo", 7));
        a.host("Ada", "");
        assert!(wait(&mut || {
            for _ in 0..6 { a.step(DT, &Input::default()); b.step(DT, &Input::default()); }
            host.send(&a.outgoing(0.1));
            guest.send(&b.outgoing(0.1));
            for n in host.news() { match n { News::Said(p, m) => a.hear(&p, &m), News::Gone(p) => a.gone(&p) } }
            for n in guest.news() { if let News::Said(p, m) = n { b.hear(&p, &m); } }
            b.joined().0 && a.net.mates.len() == 1 && b.net.mates.len() == 1
        }), "never aboard");
        assert_eq!((a.net.mates[0].name.as_str(), b.net.mates[0].name.as_str()), ("Bo", "Ada"));
        drop(guest);
        assert!(wait(&mut || { for n in host.news() { if let News::Gone(p) = n { a.gone(&p); } } a.net.mates.is_empty() }), "never left");
        assert!(Lan::join("nonsense").state() != "open");
    }
}
