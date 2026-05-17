use std::{convert::TryFrom, str};

pub struct Request<'a> {
    pub method: Method,
    pub path: &'a str,
}

#[derive(Debug)]
pub enum Method {
    Get,
}

impl<'a> TryFrom<&'a [u8]> for Request<'a> {
    type Error = ();

    fn try_from(value: &'a [u8]) -> Result<Self, Self::Error> {
        let line_end = value.windows(2).position(|w| w == b"\r\n").ok_or(())?;
        let mut parts = value[..line_end].splitn(3, |b| *b == b' ');

        let method = parts.next().ok_or(())?.try_into()?;
        let path = str::from_utf8(parts.next().ok_or(())?).map_err(|_| ())?;
        parts.next().ok_or(())?;

        Ok(Request { method, path })
    }
}

impl TryFrom<&[u8]> for Method {
    type Error = ();

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        match value {
            b"GET" => Ok(Method::Get),
            _ => Err(()),
        }
    }
}
