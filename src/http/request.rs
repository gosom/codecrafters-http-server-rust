use std::collections::HashMap;
use std::{convert::TryFrom, str};

pub struct Request<'a> {
    pub method: Method,
    pub path: &'a str,
    pub headers: HashMap<String, String>,
}

#[derive(Debug)]
pub enum Method {
    Get,
}

impl<'a> TryFrom<&'a [u8]> for Request<'a> {
    type Error = ();

    fn try_from(value: &'a [u8]) -> Result<Self, Self::Error> {
        let request = str::from_utf8(value).map_err(|_| ())?;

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

        Ok(Request {
            method,
            path,
            headers,
        })
    }
}

impl TryFrom<&str> for Method {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "GET" => Ok(Method::Get),
            _ => Err(()),
        }
    }
}
