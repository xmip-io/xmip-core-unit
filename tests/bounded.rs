//! Validate holds a Stream far larger than the pieces it reads to its
//! format's well-formedness in bounded memory, in each format it reads a
//! piece at a time: JSON and XML bare, and CSV (open problem 50; CSV and
//! XML since 2026-12-02, the owner: *Yes, go ahead*). How fast it validates
//! a small one is the module's timing program's (`tests/measured`). The
//! other formats' technologies read a Stream whole for now, which open
//! problem 50 records with each one's bound.
//!
//! One test in a program of its own: the allocator's count is the whole
//! process's, so nothing runs beside it, and the formats are judged one
//! after another.

#[path = "measured/made.rs"]
mod made;

use std::time::Instant;

use made::{CSV, JSON, XML, kept};
use node::Stage;
use xcore::settings::Given;

#[global_allocator]
static HELD: xcore::held::Counted = xcore::held::Counted;

#[test]
fn validate_holds_large_streams_in_bounded_memory_in_each_format_it_streams() {
    for (format, shape) in [("json-schema", JSON), ("csv", CSV), ("xml-schema", XML)] {
        let contract = xmip_core_unit::validate::UNIT
            .open(
                Stage::Receive,
                &[("format".to_string(), Given::Text(format.to_string()))],
            )
            .expect("opens");
        let large = kept(shape, 1_200_000);
        let started = Instant::now();
        let (held, judged) = xcore::held::above(|| contract.validate(&large).expect("judged"));
        println!(
            "Validate {format}, bare: {} MiB in {:?}, {} KiB held at most",
            large.length() / 1024 / 1024,
            started.elapsed(),
            held / 1024
        );
        assert!(judged.valid, "{format}: {:?}", judged.issues);
        assert!(held < 1024 * 1024, "{format}: held {held} bytes");
    }
}
