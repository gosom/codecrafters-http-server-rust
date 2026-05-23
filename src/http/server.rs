use super::request::{Method, Request};
use super::response::{Response, Status};
use std::fs;
use std::io::{BufRead, BufReader, Error, ErrorKind, copy};
use std::net::TcpListener;
use std::sync::Arc;
use std::thread;

pub fn start(listen_addr: &str, directory: std::path::PathBuf) {
    println!("Starting server on {}", listen_addr);

    let listener = TcpListener::bind(listen_addr).unwrap();

    let base_dir = Arc::new(directory);

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                let base_dir = Arc::clone(&base_dir);
                thread::spawn(move || {
                    if let Err(e) = handle_connection(&mut stream, base_dir.as_ref()) {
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

fn handle_connection(
    stream: &mut std::net::TcpStream,
    directory: &std::path::Path,
) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream);

    loop {
        let mut req_buf = Vec::new();

        loop {
            let mut line = Vec::new();
            let n = reader.read_until(b'\n', &mut line)?;

            if n == 0 {
                if req_buf.is_empty() {
                    return Ok(());
                }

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

        let close_connection = req
            .headers
            .get("connection")
            .map_or(false, |value| value.eq_ignore_ascii_case("close"));

        let mut status = Status::Ok;
        let mut body: Option<Vec<u8>> = None;

        let mut content_type = "text/plain";

        match req.method {
            Method::Post => match req.path {
                path if path.starts_with("/files/") => {
                    let file_path = &path["/files/".len()..];
                    if file_path.contains("..") {
                        status = Status::NotFound;
                    } else {
                        let fpath = directory.join(file_path);
                        match fs::File::create(&fpath) {
                            Ok(mut file) => {
                                let mut req_body = req.body(&mut reader);
                                match copy(&mut req_body, &mut file) {
                                    Ok(_) => status = Status::Created,
                                    Err(_) => status = Status::NotFound,
                                }
                            }
                            Err(_) => status = Status::NotFound,
                        }
                    }
                }
                _ => status = Status::NotFound,
            },
            Method::Get => match req.path {
                "/" | "/index.html" => {}
                "/user-agent" => {
                    let user_agent = req.headers.get("user-agent").map_or("", |s| s.as_str());
                    body = Some(user_agent.as_bytes().to_vec());
                }
                path if path.starts_with("/files/") => {
                    let file_path = &path["/files/".len()..];
                    if file_path.contains("..") {
                        status = Status::NotFound;
                    } else {
                        let fpath = directory.join(file_path);
                        match fs::read(&fpath) {
                            Ok(contents) => {
                                body = Some(contents);
                                content_type = "application/octet-stream";
                            }
                            Err(_) => status = Status::NotFound,
                        }
                    }
                }
                path => match path.strip_prefix("/echo/") {
                    Some(data) => body = Some(data.as_bytes().to_vec()),
                    _ => status = Status::NotFound,
                },
            },
        }

        let mut resp = Response::new(reader.get_mut());
        resp.set_status(status);
        resp.write_header("Content-Type", content_type)?;
        if close_connection {
            resp.write_header("Connection", "close")?;
        }
        resp.write(body.as_deref())?;

        if close_connection {
            break;
        }
    }

    Ok(())
}
