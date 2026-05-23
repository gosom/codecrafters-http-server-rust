use super::request::{Method, Request};
use super::response::{Response, Status};
use std::io::{BufRead, BufReader, Error, ErrorKind};
use std::net::TcpListener;
use std::thread;

pub fn start(listen_addr: &str) {
    println!("Starting server on {}", listen_addr);

    let listener = TcpListener::bind(listen_addr).unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                thread::spawn(move || {
                    if let Err(e) = handle_connection(&mut stream) {
                        println!("error: {}", e);
                    }
                });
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

    let mut resp = Response::new(reader.into_inner());

    let mut body: Option<Vec<u8>> = None;

    match req.method {
        Method::Get => match req.path {
            "/" | "/index.html" => {}
            "/user-agent" => {
                let user_agent = req.headers.get("user-agent").map_or("", |s| s.as_str());
                body = Some(user_agent.as_bytes().to_vec());
            }
            path => match path.strip_prefix("/echo/") {
                Some(data) => body = Some(data.as_bytes().to_vec()),
                _ => resp.set_status(Status::NotFound),
            },
        },
    }

    resp.write(body.as_deref())?;

    Ok(())
}
