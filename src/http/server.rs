use super::response::{Response, Status};
use std::io::Write;
use std::net::TcpListener;

pub fn start(listen_addr: &str) {
    println!("Starting server on {}", listen_addr);

    let listener = TcpListener::bind(listen_addr).unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                let resp = Response::new(Status::Ok);
                send_response(&resp, &mut stream).unwrap();
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}

fn send_response(resp: &Response, stream: &mut std::net::TcpStream) -> std::io::Result<()> {
    stream.write_all(&resp.to_bytes())?;
    stream.flush()?;
    Ok(())
}
