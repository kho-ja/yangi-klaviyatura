//! GTK alohida jarayonda ishlaydi. U sekinlashsa, klaviatura kutib qolmaydi.
use crate::desktop::Desktop;
use std::{
    fs, io,
    os::{fd::OwnedFd, unix::net::UnixDatagram},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};
use yangi_klaviyatura_daemon_common::settings::settings_path;

pub fn load() -> String {
    match fs::read_to_string(settings_path().with_file_name("desktop-linux.conf")) {
        Ok(s) => s,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => {
            eprintln!("Sozlamalar: {e}");
            String::new()
        }
    }
}
fn save(data: String) -> io::Result<()> {
    use std::io::Write;
    let path = settings_path().with_file_name("desktop-linux.conf");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension(format!("tmp.{}", std::process::id()));
    let mut file = fs::File::create_new(&tmp)?;
    file.write_all(data.as_bytes())?;
    file.sync_all()?;
    fs::rename(tmp, path)
}

pub struct Panel {
    socket: UnixDatagram,
    child: Child,
    focus: Option<Instant>,
    epoch: u64,
    dirty: bool,
}
impl Panel {
    pub fn start() -> io::Result<Self> {
        let (socket, peer) = UnixDatagram::pair()?;
        socket.set_nonblocking(true)?;
        let child = Command::new("/usr/bin/python3")
            .args(["-I", "-c", include_str!("panel.py")])
            .arg(std::env::current_exe()?)
            .stdin(Stdio::from(OwnedFd::from(peer)))
            .spawn()?;
        Ok(Self {
            socket,
            child,
            focus: None,
            epoch: 0,
            dirty: true,
        })
    }
    pub fn editable(&self) -> bool {
        self.focus
            .is_some_and(|t| t.elapsed() < Duration::from_millis(350))
    }
    pub fn command(&mut self, d: &mut Desktop, cmd: &str) {
        if d.command(cmd) {
            self.dirty = true;
            if let Err(e) = save(d.settings()) {
                eprintln!("Saqlanmadi: {e}");
            }
        }
    }
    pub fn poll(&mut self, d: &mut Desktop) -> bool {
        if !matches!(self.child.try_wait(), Ok(None)) {
            eprintln!("GTK yordamchisi to'xtadi");
            return false;
        }
        if self.focus.is_some() && !self.editable() {
            self.focus = None;
            d.reset();
            self.dirty = true;
        }
        let mut buf = [0; 64];
        while let Ok(n) = self.socket.recv(&mut buf) {
            let Ok(msg) = std::str::from_utf8(&buf[..n]) else {
                continue;
            };
            match msg {
                "quit" => return false,
                _ if msg.starts_with("focus ") => {
                    let Ok(epoch) = msg[6..].parse() else {
                        continue;
                    };
                    self.epoch = epoch;
                    d.reset();
                    self.focus = Some(Instant::now());
                    self.dirty = true;
                }
                "blur" => {
                    d.reset();
                    self.epoch = 0;
                    self.focus = None;
                    self.dirty = true;
                }
                _ if msg.starts_with("alive ") => {
                    if msg[6..].parse::<u64>().ok() == Some(self.epoch) {
                        self.focus = Some(Instant::now());
                    }
                }
                _ if msg.starts_with("shown ") => d.shown = msg[6..].parse().ok(),
                _ => self.command(d, msg),
            }
        }
        self.refresh(d);
        true
    }
    pub fn refresh(&mut self, d: &Desktop) {
        if !self.dirty {
            return;
        }
        let packet = format!(
            "{} {} {} {} {} {} {} {} {}",
            d.state.enabled as u8,
            d.old as u8,
            d.suggest as u8,
            d.state.engine.model_enabled() as u8,
            d.seen as u8,
            d.revision,
            d.selected,
            self.epoch,
            d.words.join(" ")
        );
        self.dirty = self.socket.send(packet.as_bytes()).is_err();
    }
    pub fn update(&mut self, d: &Desktop) {
        self.dirty = true;
        self.refresh(d);
    }
}
impl Drop for Panel {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
