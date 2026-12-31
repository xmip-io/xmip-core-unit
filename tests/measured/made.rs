//! Streams of small records made as they are read and kept as Streams, in
//! each format Validate reads a piece at a time — JSON, CSV and XML: what
//! the bounded-memory test (`tests/bounded.rs`) validates large and the
//! module's timing program small. Shared, not copied.

// The two test programs' own helpers: a record that cannot be made fails
// the test that asked for it.
#![cfg(test)]

use std::io::{self, Read, Write};
use std::sync::Arc;

use stream::{Content, XmipStream};
use xcore::XmipStreamId;

/// How a Stream of records is written: what opens it, each record by its
/// number, what stands between two, and what closes it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shape {
    open: &'static str,
    record: fn(&mut Vec<u8>, u64) -> io::Result<()>,
    between: &'static str,
    close: &'static str,
}

/// A JSON array of small objects.
pub(crate) const JSON: Shape = Shape {
    open: "[",
    record: json,
    between: ",",
    close: "]",
};

/// A CSV of small records under its header, a field quoted for its comma.
pub(crate) const CSV: Shape = Shape {
    open: "id,name,total\n",
    record: csv,
    between: "",
    close: "",
};

/// An XML document of small elements in a namespace its root declares.
pub(crate) const XML: Shape = Shape {
    open: "<orders xmlns='urn:example:order'>",
    record: xml,
    between: "",
    close: "</orders>",
};

fn json(out: &mut Vec<u8>, at: u64) -> io::Result<()> {
    write!(out, "{{\"id\":{at},\"name\":\"Jane & Co\",\"total\":12.5}}")
}

fn csv(out: &mut Vec<u8>, at: u64) -> io::Result<()> {
    writeln!(out, "{at},\"Jane, & Co\",12.5")
}

fn xml(out: &mut Vec<u8>, at: u64) -> io::Result<()> {
    write!(
        out,
        "<order id='{at}'><name>Jane &amp; Co</name><total>12.5</total></order>"
    )
}

/// `count` records of `shape`, made as they are read.
struct Made {
    shape: Shape,
    count: u64,
}

/// One read of [`Made`]: the piece at hand, kept and cleared between
/// records, and how much of it was read.
struct Reading {
    shape: Shape,
    count: u64,
    at: u64,
    pending: Vec<u8>,
    sent: usize,
}

impl Content for Made {
    fn reader(&self) -> io::Result<Box<dyn Read + Send + '_>> {
        Ok(Box::new(Reading {
            shape: self.shape,
            count: self.count,
            at: 0,
            pending: self.shape.open.as_bytes().to_vec(),
            sent: 0,
        }))
    }
}

impl Read for Reading {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        while self.sent == self.pending.len() && self.at <= self.count {
            self.pending.clear();
            self.sent = 0;
            if self.at < self.count {
                if self.at > 0 {
                    self.pending
                        .extend_from_slice(self.shape.between.as_bytes());
                }
                (self.shape.record)(&mut self.pending, self.at)?;
            } else {
                self.pending.extend_from_slice(self.shape.close.as_bytes());
            }
            self.at += 1;
        }
        let rest = &self.pending[self.sent..];
        let taken = out.len().min(rest.len());
        out[..taken].copy_from_slice(&rest[..taken]);
        self.sent += taken;
        Ok(taken)
    }
}

/// `count` records of `shape`, kept as a Stream made as it is read.
pub(crate) fn kept(shape: Shape, count: u64) -> XmipStream {
    let made = Made { shape, count };
    let mut reader = made
        .reader()
        .expect("records made in memory should be read");
    let length = io::copy(&mut reader, &mut io::sink()).expect("every record should be made");
    drop(reader);
    XmipStream::kept(XmipStreamId::new(1), length, None, Arc::new(made))
}
