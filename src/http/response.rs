pub struct Response {
    pub status: Status,
}

impl Response {
    pub fn new(status: Status) -> Self {
        Self { status }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut ans = Vec::new();

        // status line
        ans.extend_from_slice(b"HTTP/1.1 ");
        ans.extend_from_slice(self.status.code().to_string().as_bytes());
        ans.extend_from_slice(b" ");
        ans.extend_from_slice(self.status.reason().as_bytes());
        ans.extend_from_slice(b"\r\n");
        ans.extend_from_slice(b"\r\n");

        ans
    }
}

pub enum Status {
    Ok,
    NotFound,
}

impl Status {
    pub fn code(&self) -> u16 {
        match self {
            Status::Ok => 200,
            Status::NotFound => 404,
        }
    }

    pub fn reason(&self) -> &str {
        match self {
            Status::Ok => "OK",
            Status::NotFound => "Not Found",
        }
    }
}
