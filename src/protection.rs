//! Encryption and Signature: `xmip-core-prepare`'s units over the engines
//! this module links, the first `rpgp` for `OpenPGP`. CMS and JOSE are
//! formats a step may name and no engine here implements yet: a step
//! naming one is refused, in words, when it is opened.

use node::Stage;
use node::unit::Unit;
use prepare::Prepare;
use prepare::declaration::{ENCRYPTION_UNIT, SIGNATURE_UNIT};
use prepare::protection::ProtectionEngine;

use crate::Values;

/// The engines linked.
const ENGINES: &[&dyn ProtectionEngine] = &[
    #[cfg(feature = "prepare-rpgp")]
    &rpgp::Rpgp,
];

/// Encryption, as the standard module declares it.
pub const ENCRYPTION: Unit<dyn Prepare> = Unit::new(ENCRYPTION_UNIT, encryption);

/// Signature, as the standard module declares it.
pub const SIGNATURE: Unit<dyn Prepare> = Unit::new(SIGNATURE_UNIT, signature);

/// Both, as a program hands them to a node.
pub const UNITS: &[&Unit<dyn Prepare>] = &[&ENCRYPTION, &SIGNATURE];

fn encryption(stage: Stage, values: &Values) -> Result<Box<dyn Prepare>, String> {
    prepare::protection::open_encryption(ENGINES, stage, values)
}

fn signature(stage: Stage, values: &Values) -> Result<Box<dyn Prepare>, String> {
    prepare::protection::open_signature(ENGINES, stage, values)
}

#[cfg(test)]
mod tests {
    use super::*;
    use xcore::settings::given;

    #[test]
    fn internal_payload_protection_requires_the_configured_direction_and_keys() {
        let mut settings = vec![given("format", "openpgp"), given("engine", "rpgp")];
        let refusal = |settings: &[_]| {
            ENCRYPTION
                .open(Stage::Process, settings)
                .err()
                .expect("incomplete step")
        };
        let missing = refusal(&settings);
        assert!(missing.contains("'decrypt' or 'encrypt'"), "{missing}");

        settings.push(given("direction", "encrypt"));
        let outward = refusal(&settings);
        assert!(outward.contains("recipients"), "{outward}");

        settings[2] = given("direction", "decrypt");
        let inward = refusal(&settings);
        assert!(inward.contains("key"), "{inward}");
    }

    #[test]
    fn a_format_no_engine_here_implements_is_refused_in_words() {
        let formatted = |format: &str| {
            [
                given("format", format),
                given("engine", "any"),
                given("key", "key.pem"),
            ]
        };
        let refused = ENCRYPTION
            .open(Stage::Receive, &formatted("cms"))
            .err()
            .expect("refused");
        assert!(refused.contains("no cms engine called 'any'"), "{refused}");
        let refused = SIGNATURE
            .open(Stage::Send, &formatted("openpgp"))
            .err()
            .expect("refused");
        assert!(refused.contains("it has rpgp"), "{refused}");
    }
}
