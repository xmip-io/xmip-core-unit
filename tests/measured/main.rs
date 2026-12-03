//! The module's timing program (`doc/governance/rust-style.md` section
//! 5c): Validate held to the millisecond rule. A plain `cargo test` leaves
//! it out; the landing runs it after every other test of the module, alone,
//! one test at a time (`cargo test --test measured --all-features --
//! --test-threads=1`), so what is measured is Xmip's work and not its
//! neighbors':
//!
//! - Validate judges a small Stream well within a millisecond in each
//!   format it reads a piece at a time, JSON, CSV and XML, made as
//!   `tests/bounded.rs` makes its large ones (`made.rs`, shared).

mod made;

use std::time::{Duration, Instant};

use made::{CSV, JSON, XML, kept};
use node::Stage;
use xcore::settings::Given;

#[test]
fn validate_judges_a_small_stream_at_once_in_each_format_it_streams() {
    for (format, shape) in [("json-schema", JSON), ("csv", CSV), ("xml-schema", XML)] {
        let contract = xmip_core_unit::validate::UNIT
            .open(
                Stage::Receive,
                &[("format".to_string(), Given::Text(format.to_string()))],
            )
            .expect("opens");
        let small = kept(shape, 10);
        let rounds: Vec<Duration> = (0..50)
            .map(|_| {
                let started = Instant::now();
                assert!(contract.validate(&small).expect("judged").valid);
                started.elapsed()
            })
            .collect();
        let spread = xcore::latency::spread(&format!("Validate {format}, ten records"), rounds);
        assert!(
            spread.fastest_of_five < Duration::from_millis(1),
            "{format}: {spread:?}"
        );
    }
}
