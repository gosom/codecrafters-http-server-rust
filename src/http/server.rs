use super::request::Request;
use super::response::{Response, Status};
use std::io::{Read, Write};
use std::net::TcpListener;

pub fn start(listen_addr: &str) {
    println!("Starting server on {}", listen_addr);

    let listener = TcpListener::bind(listen_addr).unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                if let Err(e) = handle_connection(&mut stream) {
                    println!("error: {}", e);
                }
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}

fn handle_connection(stream: &mut std::net::TcpStream) -> std::io::Result<()> {
    let mut buf = [0; 1024];
    let n = stream.read(&mut buf)?;
    let req = Request::try_from(&buf[..n]).unwrap();

    let resp = match req.method {
        super::request::Method::Get => match req.path {
            "/" | "/index.html" => Response::new(Status::Ok),
            _ => Response::new(Status::NotFound),
        },
    };
    send_response(&resp, stream)?;

    Ok(())
}

fn send_response(resp: &Response, stream: &mut std::net::TcpStream) -> std::io::Result<()> {
    stream.write_all(&resp.to_bytes())?;
    stream.flush()?;
    Ok(())
}
