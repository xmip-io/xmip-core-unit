//! Validate: a Stream held to its format's well-formedness, and to a
//! contract where the step names one, through the contract technology the
//! step's `format` names (ADR-0010, ADR-0042). The technologies are the
//! contract capability's own, linked here; nothing is parsed twice.
//! Whether a step validates at all stays the artifact's `validate`
//! (ADR-0031, amendment 2026-10-05). A custom contract is a unit of its
//! own module, with the capability `validate`, opened the same way.
//!
//! A contract reads nothing over a network: a reference outside a schema
//! is refused by the technology when the step is opened, never fetched.

use contract::{Contract, ContractFactory};
use node::Stage;
use node::unit::Unit;
use xcore::settings::{Applies, given};

use crate::Values;

use contract::validate::{DECLARATION, VALIDATE as NAME};

/// Every contract technology this build links into the standard module, each
/// by its feature, by the word a step's `format` names it with.
pub const FACTORIES: &[&dyn ContractFactory] = &[
    #[cfg(feature = "contract-asyncapi")]
    &asyncapi::AsyncApiFactory,
    #[cfg(feature = "contract-avro")]
    &avro::AvroFactory,
    #[cfg(feature = "contract-csv")]
    &csv::CsvFactory,
    #[cfg(feature = "contract-edi-edifact")]
    &edifact::EdifactFactory,
    #[cfg(feature = "contract-edi-x12")]
    &x12::X12Factory,
    #[cfg(feature = "contract-fhir")]
    &fhir::FhirFactory,
    #[cfg(feature = "contract-fixed-width")]
    &fixed_width::FixedWidthFactory,
    #[cfg(feature = "contract-graphql-schema")]
    &graphql_schema::GraphqlSchemaFactory,
    #[cfg(feature = "contract-hl7-v2")]
    &hl7_v2::Hl7v2Factory,
    #[cfg(feature = "contract-json-schema")]
    &json_schema::JsonSchemaFactory,
    #[cfg(feature = "contract-openapi")]
    &openapi::OpenApiFactory,
    #[cfg(feature = "contract-protobuf")]
    &protobuf::ProtobufFactory,
    #[cfg(feature = "contract-regex")]
    &regex::RegexContractFactory,
    #[cfg(feature = "contract-schematron")]
    &schematron::SchematronFactory,
    #[cfg(feature = "contract-sql")]
    &contract_sql::SqlFactory,
    #[cfg(feature = "contract-toml")]
    &toml::TomlFactory,
    #[cfg(feature = "contract-toon")]
    &toon::ToonFactory,
    #[cfg(feature = "contract-wsdl")]
    &wsdl::WsdlFactory,
    #[cfg(feature = "contract-xml-schema")]
    &xml_schema::XmlSchemaFactory,
    #[cfg(feature = "contract-yaml")]
    &yaml::YamlFactory,
];

/// Validate, as the standard module declares it.
pub const UNIT: Unit<dyn Contract> = Unit::new(DECLARATION, open);

fn open(_: Stage, values: &Values) -> Result<Box<dyn Contract>, String> {
    let format = values.text("format");
    let factory = FACTORIES
        .iter()
        .find(|factory| factory.technology() == format)
        .ok_or_else(|| {
            let linked = FACTORIES.iter().map(|factory| factory.technology());
            format!(
                "{NAME}: no contract technology is called '{format}'; this node has {}",
                xcore::listed(linked)
            )
        })?;
    let settings = values
        .optional_text("contract")
        .map_or_default(|contract| vec![given("reference", contract)]);
    factory
        .open(Applies::Both, &settings)
        .map_err(|refused| format!("{NAME}: {refused}"))
}

#[cfg(test)]
mod verification;

#[cfg(test)]
mod tests {
    use super::*;
    use stream::XmipStream;

    #[test]
    fn a_format_no_technology_here_has_is_refused_naming_those_it_has() {
        let refused = opened(&[("format", "relax-ng")]).err().expect("refused");
        assert!(
            refused.contains("no contract technology is called 'relax-ng'"),
            "{refused}"
        );
        assert!(refused.contains("xml-schema"), "{refused}");
    }

    fn opened(pairs: &[(&str, &str)]) -> Result<Box<dyn Contract>, String> {
        let pairs: Vec<_> = pairs
            .iter()
            .map(|(name, value)| given(*name, *value))
            .collect();
        UNIT.open(Stage::Receive, &pairs)
    }

    #[test]
    fn a_format_alone_holds_well_formedness() {
        let xml = opened(&[("format", "xml-schema")]).expect("opens");
        let stream = |text: &str| {
            XmipStream::new(xcore::XmipStreamId::new(1), text.as_bytes().to_vec(), None)
        };
        assert!(xml.validate(&stream("<a><b/></a>")).expect("judged").valid);
        assert!(!xml.validate(&stream("<a><b></a>")).expect("judged").valid);
        let json = opened(&[("format", "json-schema")]).expect("opens");
        assert!(
            json.validate(&stream("{\"a\":[1,2]}"))
                .expect("judged")
                .valid
        );
        assert!(!json.validate(&stream("{\"a\":")).expect("judged").valid);
    }

    #[test]
    fn a_remote_reference_is_refused_when_the_step_opens_and_never_fetched() {
        let directory = file::temporary::Folder::new("unit-validate");
        let schema = directory.join("remote.json");
        std::fs::write(
            &schema,
            r#"{"properties":{"a":{"$ref":"https://example.test/a.json"}}}"#,
        )
        .expect("written");
        let place = schema.to_string_lossy().into_owned();
        let refused = opened(&[("format", "json-schema"), ("contract", &place)])
            .err()
            .expect("refused");
        assert!(refused.contains("over a network"), "{refused}");
        let xsd = directory.join("import.xsd");
        std::fs::write(
            &xsd,
            r#"<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema"><xs:import schemaLocation="https://example.test/b.xsd"/></xs:schema>"#,
        )
        .expect("written");
        let place = xsd.to_string_lossy().into_owned();
        let refused = opened(&[("format", "xml-schema"), ("contract", &place)])
            .err()
            .expect("refused");
        assert!(refused.contains("import"), "{refused}");
    }
}
