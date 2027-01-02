//! Stylesheet: `xmip-core-transform`'s XSLT unit over the engines this
//! module links, `xmip`, Xmip's own, for XSLT 1.0 to 3.0 and `xrust` for 1.0: an
//! engine is a technology of the trait,
//! admitted only where it reaches no network (`test/Offline.Test.ps1`); a
//! step chooses by `engine`, and one naming an engine not linked is refused,
//! in words, when it is opened.

use node::Stage;
use node::unit::Unit;
use transform::Transform;
use transform::stylesheet::{DECLARATION, StylesheetEngine};

use crate::Values;

/// The engines linked.
const ENGINES: &[&dyn StylesheetEngine] = &[
    #[cfg(feature = "transform-xslt")]
    &xslt::Xslt,
    #[cfg(feature = "transform-xrust")]
    &xrust::Xrust,
];

/// Stylesheet, as the standard module declares it.
pub const UNIT: Unit<dyn Transform> = Unit::new(DECLARATION, open);

/// It, as a program hands it to a node.
pub const UNITS: &[&Unit<dyn Transform>] = &[&UNIT];

fn open(stage: Stage, values: &Values) -> Result<Box<dyn Transform>, String> {
    transform::stylesheet::open(ENGINES, stage, values)
}

#[cfg(test)]
mod tests {
    use message::{XmipMessage, XmipMessageSection, XmipMessageTreatment};
    use xcore::settings::given;
    use xcore::{SectionId, XmipMessageId, XmipStreamId};

    use super::*;

    #[test]
    fn a_step_applies_an_xslt_1_0_map_by_the_engine_it_names() {
        for engine in ["xrust", "xmip"] {
            applies(engine);
        }
    }

    fn applies(engine: &str) {
        let folder = file::temporary::Folder::new("unit-stylesheet");
        let place = folder.join("invoice.xsl");
        let map = "<xsl:stylesheet version='1.0' \
                   xmlns:xsl='http://www.w3.org/1999/XSL/Transform'>\
                   <xsl:output omit-xml-declaration='yes'/>\
                   <xsl:template match='/'><Invoice><xsl:value-of select='Order/Id'/></Invoice>\
                   </xsl:template></xsl:stylesheet>";
        std::fs::write(&place, map).expect("the map is written");
        let place = place.to_str().expect("a Unicode path");
        let step = [given("engine", engine), given("stylesheet", place)];
        let unit = UNIT.open(Stage::Send, &step).expect("the engine is linked");
        let stream = stream::XmipStream::new(XmipStreamId::new(1), Vec::new(), None);
        let section = XmipMessageSection::new(SectionId::new(2), None, stream, None);
        let message = XmipMessage::received(
            XmipMessageId::new(3),
            vec![section],
            context::Context::new(),
            XmipMessageTreatment::BUSINESS,
        );
        let mut out = Vec::new();
        unit.transform(&message, &mut &b"<Order><Id>A-1</Id></Order>"[..], &mut out)
            .expect("transforms");
        assert_eq!(out, b"<Invoice>A-1</Invoice>");
    }
}
