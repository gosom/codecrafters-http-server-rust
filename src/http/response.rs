use std::io::Write;

pub struct Response<'a> {
    status: Status,
    stream: &'a mut std::net::TcpStream,
    status_written: bool,
}

impl<'a> Response<'a> {
    pub fn new(stream: &'a mut std::net::TcpStream) -> Self {
        Self {
            status: Status::Ok,
            stream,
            status_written: false,
        }
    }

    pub fn set_status(&mut self, status: Status) {
        self.status = status;
    }

    pub fn write_header(&mut self, key: &str, value: &str) -> std::io::Result<()> {
        self.write_status_line()?;

        self.stream.write_all(key.as_bytes())?;
        self.stream.write_all(b": ")?;
        self.stream.write_all(value.as_bytes())?;
        self.stream.write_all(b"\r\n")?;

        Ok(())
    }

    pub fn write(&mut self, body: Option<&[u8]>) -> std::io::Result<()> {
        if !self.status_written {
            self.write_status_line()?;
        }

        match body {
            Some(body) => {
                let content_length = body.len().to_string();
                self.write_header("Content-Length", &content_length)?;

                self.stream.write_all(b"\r\n")?;
                self.stream.write_all(body)?;
            }

            _ => {
                self.write_header("Content-Length", "0")?;
                self.stream.write_all(b"\r\n")?;
            }
        }

        Ok(())
    }

    fn write_status_line(&mut self) -> std::io::Result<()> {
        if self.status_written {
            return Ok(());
        }

        let mut ans = Vec::new();

        ans.extend_from_slice(b"HTTP/1.1 ");
        ans.extend_from_slice(self.status.code().to_string().as_bytes());
        ans.extend_from_slice(b" ");
        ans.extend_from_slice(self.status.reason().as_bytes());
        ans.extend_from_slice(b"\r\n");

        self.stream.write_all(&ans)?;
        self.status_written = true;

        Ok(())
    }
}

pub enum Status {
    Ok,
    NotFound,
    Created,
}

impl Status {
    pub fn code(&self) -> u16 {
        match self {
            Status::Ok => 200,
            Status::Created => 201,
            Status::NotFound => 404,
        }
    }

    pub fn reason(&self) -> &str {
        match self {
            Status::Ok => "OK",
            Status::Created => "Created",
            Status::NotFound => "Not Found",
        }
    }
}
