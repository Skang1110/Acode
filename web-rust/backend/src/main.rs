use std::net::{TcpListener, TcpStream};
use std::io::{Read, Write};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

fn get_secret() -> u32 {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    ((secs % 10) + 1) as u32
}

fn handle(mut stream: TcpStream) {
    let mut buffer = [0; 2048];
    stream.read(&mut buffer).unwrap();
    let req = String::from_utf8_lossy(&buffer).to_string();

    // API JAM DARI RUST
    if req.contains("GET /api/jam") {
        let secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
        let jam = (secs / 3600 + 7) % 24;
        let menit = (secs / 60) % 60;
        let detik = secs % 60;
        let json = format!("{{\"jam\":\"{:02}:{:02}:{:02} WIB\"}}", jam, menit, detik);
        let res = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}", json.len(), json);
        stream.write_all(res.as_bytes()).unwrap();
        return;
    }

    // API GAME TEBAK ANGKA
    if req.contains("GET /api/tebak") {
        let tebakan: i32 = req.split("tebakan=").nth(1).unwrap_or("0").split(|c| c==' ' || c=='&' || c=='\r' || c=='\n').next().unwrap_or("0").parse().unwrap_or(0);
        let secret = get_secret() as i32;
        let (msg, menang) = if tebakan == secret { (format!("BENAR BRE! Angkanya {} 🎉", secret), true) } else if tebakan < secret { ("KEKECILAN BRE! Naikin dikit! 👆".to_string(), false) } else { ("KEGEDEAN BRE! Turunin dikit! 👇".to_string(), false) };
        let json = format!("{{\"msg\":\"{}\",\"menang\":{}}}", msg, menang);
        let res = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}", json.len(), json);
        stream.write_all(res.as_bytes()).unwrap();
        return;
    }

    // HALAMAN UTAMA
    let html = fs::read_to_string("../frontend/index.html").unwrap_or("Error bre!".to_string());
    let res = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\n\r\n{}", html.len(), html);
    stream.write_all(res.as_bytes()).unwrap();
    stream.flush().unwrap();
}

fn main() {
    let listener = TcpListener::bind("0.0.0.0:8080").unwrap();
    println!("SERVER GACOR JALAN DI http://localhost:8080 🔥");
    for s in listener.incoming() { handle(s.unwrap()); }
}
