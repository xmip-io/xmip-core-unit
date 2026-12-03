//! Streams of small records made as they are read and kept as Streams, in
//! each format Validate reads a piece at a time — JSON, CSV and XML: what
//! the bounded-memory test (`tests/bounded.rs`) validates large and the
//! module's timing program small. Shared, not copied.

use std::io::{self, Read};
use std::sync::Arc;

use stream::{Content, Stream};
use xcore::StreamId;

/// How a Stream of records is written: what opens it, each record by its
/// number, what stands between two, and what closes it.
#[derive(Clone, Copy)]
pub struct Shape {
    open: &'static str,
    record: fn(u64) -> String,
    between: &'static str,
    close: &'static str,
}

/// A JSON array of small objects.
pub const JSON: Shape = Shape {
    open: "[",
    record: json,
    between: ",",
    close: "]",
};

/// A CSV of small records under its header, a field quoted for its comma.
pub const CSV: Shape = Shape {
    open: "id,name,total\n",
    record: csv,
    between: "",
    close: "",
};

/// An XML document of small elements in a namespace its root declares.
pub const XML: Shape = Shape {
    open: "<orders xmlns='urn:example:order'>",
    record: xml,
    between: "",
    close: "</orders>",
};

fn json(at: u64) -> String {
    format!("{{\"id\":{at},\"name\":\"Jane & Co\",\"total\":12.5}}")
}

fn csv(at: u64) -> String {
    format!("{at},\"Jane, & Co\",12.5\n")
}

fn xml(at: u64) -> String {
    format!("<order id='{at}'><name>Jane &amp; Co</name><total>12.5</total></order>")
}

/// `count` records of `shape`, made as they are read.
struct Made {
    shape: Shape,
    count: u64,
}

struct Reading {
    shape: Shape,
    count: u64,
    at: u64,
    pending: Vec<u8>,
}

impl Content for Made {
    fn reader(&self) -> io::Result<Box<dyn Read + Send + '_>> {
        Ok(Box::new(Reading {
            shape: self.shape,
            count: self.count,
            at: 0,
            pending: self.shape.open.as_bytes().to_vec(),
        }))
    }
}

impl Read for Reading {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        while self.pending.is_empty() && self.at <= self.count {
            self.pending = if self.at < self.count {
                let between = if self.at > 0 { self.shape.between } else { "" };
                format!("{between}{}", (self.shape.record)(self.at)).into_bytes()
            } else {
                self.shape.close.as_bytes().to_vec()
            };
            self.at += 1;
        }
        let taken = out.len().min(self.pending.len());
        out[..taken].copy_from_slice(&self.pending[..taken]);
        self.pending.drain(..taken);
        Ok(taken)
    }
}

/// `count` records of `shape`, kept as a Stream made as it is read.
pub fn kept(shape: Shape, count: u64) -> Stream {
    let made = Made { shape, count };
    let length = io::copy(&mut made.reader().expect("a reader"), &mut io::sink()).expect("made");
    Stream::kept(StreamId::new(1), length, None, Arc::new(made))
}
