use std::collections::HashMap;
use std::io::{Read, Take};
use std::{convert::TryFrom, str};

pub struct Request<'a> {
    pub method: Method,
    pub path: &'a str,
    pub headers: HashMap<String, String>,
    pub content_length: u64,
}

#[derive(Debug)]
pub enum Method {
    Get,
    Post,
}

impl<'a> TryFrom<&'a [u8]> for Request<'a> {
    type Error = ();

    fn try_from(value: &'a [u8]) -> Result<Self, Self::Error> {
        let header_end = value.windows(4).position(|w| w == b"\r\n\r\n").ok_or(())?;

        let request = str::from_utf8(&value[..header_end]).map_err(|_| ())?;

        let mut lines = request.lines();

        let request_line = lines.next().ok_or(())?;
        let mut parts = request_line.splitn(3, ' ');

        let method = parts.next().ok_or(())?.try_into()?;
        let path = parts.next().ok_or(())?;
        parts.next().ok_or(())?;

        let mut headers = HashMap::new();

        for line in lines {
            if line.is_empty() {
                break;
            }

            let (key, value) = line.split_once(':').ok_or(())?;

            headers.insert(key.trim().to_ascii_lowercase(), value.trim().to_string());
        }

        let content_length = headers
            .get("content-length")
            .map(|v| v.parse::<u64>().map_err(|_| ()))
            .transpose()?
            .unwrap_or(0);

        Ok(Request {
            method,
            path,
            headers,
            content_length,
        })
    }
}

impl Request<'_> {
    pub fn body<'a, R: Read + ?Sized>(&self, reader: &'a mut R) -> Take<&'a mut R> {
        reader.take(self.content_length)
    }
}

impl TryFrom<&str> for Method {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "GET" => Ok(Method::Get),
            "POST" => Ok(Method::Post),
            _ => Err(()),
        }
    }
}
