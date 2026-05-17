use super::request::Request;
use super::response::{Response, Status};
use std::io::{BufRead, BufReader, Error, ErrorKind, Write};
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
    let mut reader = BufReader::new(stream);
    let mut req_buf = Vec::new();

    loop {
        let mut line = Vec::new();
        let n = reader.read_until(b'\n', &mut line)?;

        if n == 0 {
            break;
        }

        let is_headers_end = line == b"\r\n";
        req_buf.extend_from_slice(&line);

        if is_headers_end {
            break;
        }
    }

    let req = Request::try_from(req_buf.as_slice())
        .map_err(|_| Error::new(ErrorKind::InvalidData, "invalid HTTP request"))?;

    let resp = match req.method {
        super::request::Method::Get => match req.path {
            "/" | "/index.html" => Response::new(Status::Ok),
            _ => Response::new(Status::NotFound),
        },
    };
    send_response(&resp, reader.into_inner())?;

    Ok(())
}

fn send_response(resp: &Response, stream: &mut std::net::TcpStream) -> std::io::Result<()> {
    stream.write_all(&resp.to_bytes())?;
    stream.flush()?;
    Ok(())
}
