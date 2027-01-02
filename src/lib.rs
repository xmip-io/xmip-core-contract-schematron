#![forbid(unsafe_code)]

//! The Schematron content contract — a technology of `xmip-core-contract`.
//!
//! Two claims, decided 2026-09-07: **well-formedness is a given** — the Stream
//! parses as XML — and **conformance is a given once a contract is named**: a
//! Receive or Send Location that refers to this contract with a Schematron
//! bound has every Stream held to its rules.
//!
//! Schematron is what the XML business world validates *rules* with, over and
//! above structure: Peppol BIS and UBL e-invoicing, ISO 20022 payments, HL7 CDA.
//! A rule is an `XPath` context and a set of assertions, and a failed assertion
//! carries the human sentence its author wrote — which is what an operator sees.
//! [`rules`] reads ISO Schematron whole.
//!
//! **Built with its `declaration` feature alone** the crate is
//! [`declaration`].

#[cfg(feature = "declaration")]
pub mod declaration;

#[cfg(feature = "default")]
mod place;
#[cfg(feature = "default")]
pub mod rules;

#[cfg(feature = "default")]
use codec::xml::model;
#[cfg(feature = "default")]
use contract::{
    Contract, ContractDescriptor, ContractError, ContractFactory, ContractId, ValidationIssue,
    ValidationResult,
};
#[cfg(feature = "default")]
use rules::Rules;
#[cfg(feature = "default")]
use std::sync::Arc;
#[cfg(feature = "default")]
use stream::BaseStream;
#[cfg(feature = "default")]
use xcore::settings::Settings;

/// The Schematron contract, bare or bound to rules.
#[cfg(feature = "default")]
#[derive(Debug)]
pub struct Schematron {
    descriptor: ContractDescriptor,
    rules: Option<Rules>,
}

#[cfg(feature = "default")]
impl Schematron {
    /// Well-formedness only.
    #[must_use]
    pub fn new() -> Self {
        Self {
            descriptor: descriptor("schematron".to_string()),
            rules: None,
        }
    }

    /// Well-formedness and the rules in the Schematron document `text`,
    /// which stands alone: it reads no other.
    ///
    /// # Errors
    /// The document must be well-formed, rooted at `schema` in an ISO
    /// Schematron namespace, and every `XPath` in it must compile.
    pub fn with_rules(text: &str) -> Result<Self, ContractError> {
        Rules::parse(text, None).map(Self::bound)
    }

    fn bound(rules: Rules) -> Self {
        let name = rules.title().unwrap_or("bound");
        Self {
            descriptor: descriptor(format!("schematron:{name}")),
            rules: Some(rules),
        }
    }

    /// Whether rules are bound.
    #[must_use]
    pub fn is_bound(&self) -> bool {
        self.rules.is_some()
    }
}

#[cfg(feature = "default")]
impl Default for Schematron {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(feature = "default")]
fn descriptor(id: String) -> ContractDescriptor {
    ContractDescriptor {
        id: ContractId(id),
        version: "1".to_string(),
        representation: codec::mime::XML.to_string(),
    }
}

#[cfg(feature = "default")]
impl Contract for Schematron {
    fn descriptor(&self) -> &ContractDescriptor {
        &self.descriptor
    }

    fn identify(&self, stream: &BaseStream) -> Result<bool, ContractError> {
        contract::media::holds_xml(stream)
    }

    fn validate(&self, stream: &BaseStream) -> Result<ValidationResult, ContractError> {
        let text = match contract::text(stream)? {
            Ok(text) => text,
            Err(error) => return Ok(malformed(format!("not UTF-8 text: {error}"))),
        };
        let judged = match &self.rules {
            Some(rules) => match stream.form(|_| model::sent(text)) {
                Ok(document) => Ok(rules.check(&document, text)?),
                Err(refused) => Err(Arc::unwrap_or_clone(refused)),
            },
            None => codec::xml::well_formed(text.as_bytes())
                .map_err(contract::unread)?
                .map(|()| Vec::new()),
        };
        Ok(ValidationResult::of(judged.unwrap_or_else(|refused| {
            vec![ValidationIssue::at(
                "malformed",
                format!("not well-formed XML: {refused}"),
                format!("byte {}", refused.at),
            )]
        })))
    }
}

#[cfg(feature = "default")]
fn malformed(message: String) -> ValidationResult {
    ValidationResult::of(vec![ValidationIssue::malformed(message)])
}

/// Loads the contract a Location names: an empty reference is the bare
/// contract, anything else is the path of a Schematron file.
#[cfg(feature = "default")]
#[derive(Debug)]
pub struct SchematronFactory;

#[cfg(feature = "default")]
impl ContractFactory for SchematronFactory {
    fn technology(&self) -> &'static str {
        declaration::NAME
    }

    fn settings(&self) -> &'static Settings {
        declaration::SETTINGS
    }

    fn load(&self, reference: &str) -> Result<Box<dyn Contract>, ContractError> {
        if reference.trim().is_empty() {
            return Ok(Box::new(Schematron::new()));
        }
        let place = std::path::Path::new(reference);
        let text = codec::xml::file(place).map_err(|error| ContractError {
            message: format!("cannot read rules {reference}: {error}"),
        })?;
        let rules = Rules::parse(&text, Some(place))?;
        Ok(Box::new(Schematron::bound(rules)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use contract::fixture::stream;

    const INVOICE: &str = r#"<sch:schema xmlns:sch="http://purl.oclc.org/dsdl/schematron">
  <sch:title>Invoice rules</sch:title>
  <sch:ns prefix="inv" uri="urn:example:invoice"/>
  <sch:pattern id="totals">
    <sch:rule context="inv:Invoice">
      <sch:assert test="inv:Line" id="BR-01">An invoice has at least one line.</sch:assert>
      <sch:assert test="number(inv:Total) = sum(inv:Line/inv:Amount)" id="BR-02"
        >The total equals the sum of the lines.</sch:assert>
      <sch:report test="inv:Note and string-length(inv:Note) > 20"
        >A long note is unusual.</sch:report>
    </sch:rule>
    <sch:rule context="inv:Line">
      <sch:assert test="number(inv:Amount) >= 0">A line amount is not negative.</sch:assert>
    </sch:rule>
  </sch:pattern>
</sch:schema>"#;

    #[test]
    fn bare_contract_holds_well_formed_xml_only() {
        let bare = Schematron::new();
        assert!(
            bare.validate(&stream("<a><b/></a>"))
                .expect("a Stream in memory should be judged")
                .valid
        );
        let broken = bare
            .validate(&stream("<a><b></a>"))
            .expect("a Stream in memory should be judged");
        assert_eq!(broken.issues[0].code, "malformed");
    }

    #[test]
    fn what_was_parsed_to_judge_is_what_a_path_reads() {
        let bound = Schematron::with_rules(INVOICE).expect("the invoice rules should bind");
        let invoice = stream("<a/>");
        let _kept = invoice.keep_forms();
        let judged = bound.validate(&invoice);
        assert!(judged.expect("a Stream in memory should be judged").valid);
        assert!(invoice.take_form::<xml_engine::Document>().is_some());
    }

    #[test]
    fn bound_contract_holds_a_conforming_invoice() {
        let bound = Schematron::with_rules(INVOICE).expect("the invoice rules should bind");
        assert_eq!(bound.descriptor().id.0, "schematron:Invoice rules");
        let text = r#"<Invoice xmlns="urn:example:invoice"><Line><Amount>10</Amount></Line>
          <Line><Amount>5</Amount></Line><Total>15</Total></Invoice>"#;
        let held = bound
            .validate(&stream(text))
            .expect("a Stream in memory should be judged");
        assert!(held.valid, "issues: {:?}", held.issues);
    }

    #[test]
    fn bound_contract_reports_each_failed_assertion_with_its_words() {
        let bound = Schematron::with_rules(INVOICE).expect("the invoice rules should bind");
        let text = r#"<Invoice xmlns="urn:example:invoice"><Line><Amount>-1</Amount></Line>
          <Total>9</Total><Note>This note is definitely longer than twenty</Note></Invoice>"#;
        let held = bound
            .validate(&stream(text))
            .expect("a Stream in memory should be judged");
        assert!(!held.valid);
        let seen: Vec<(&str, &str, Option<&str>)> = held
            .issues
            .iter()
            .map(|i| (i.code.as_ref(), i.message.as_str(), i.path.as_deref()))
            .collect();
        assert!(
            seen.contains(&(
                "BR-02",
                "The total equals the sum of the lines.",
                Some("/Invoice")
            )),
            "{seen:?}"
        );
        assert!(
            seen.contains(&(
                "assert",
                "A line amount is not negative.",
                Some("/Invoice/Line")
            )),
            "{seen:?}"
        );
        assert!(
            seen.contains(&("report", "A long note is unusual.", Some("/Invoice"))),
            "{seen:?}"
        );
    }

    #[test]
    fn a_warning_alone_lets_the_invoice_through_and_is_said() {
        let rules = INVOICE.replace("id=\"BR-02\"", "id=\"BR-02\" flag=\"warning\"");
        let bound = Schematron::with_rules(&rules).expect("the invoice rules should bind");
        let judged = |line: &str| {
            let text =
                format!("<Invoice xmlns='urn:example:invoice'>{line}<Total>9</Total></Invoice>");
            bound
                .validate(&stream(&text))
                .expect("a Stream in memory should be judged")
        };
        let warned = judged("<Line><Amount>1</Amount></Line>");
        assert!(warned.valid, "issues: {:?}", warned.issues);
        assert_eq!(warned.issues.len(), 1);
        assert_eq!(warned.issues[0].code, "BR-02");
        assert!(!judged("").valid, "an error beside the warning refuses it");
    }

    #[test]
    fn the_factory_loads_bare_and_bound() {
        let factory = SchematronFactory;
        assert_eq!(factory.technology(), "schematron");
        let bare = factory
            .load("")
            .expect("an empty reference should load the bare contract");
        assert_eq!(bare.descriptor().id.0, "schematron");
        let dir = file::temporary::Folder::new("schematron");
        let file = dir.join("invoice.sch");
        std::fs::write(&file, INVOICE).expect("the rules should be written to the test's folder");
        let bound = factory
            .load(file.to_str().expect("the test's folder should be UTF-8"))
            .expect("the rules file should bind");
        assert_eq!(bound.descriptor().id.0, "schematron:Invoice rules");
        let missing = dir.join("missing.sch");
        assert!(
            factory
                .load(missing.to_str().expect("the test's folder should be UTF-8"))
                .is_err()
        );
    }

    #[test]
    fn schematron_declares_its_settings_and_reads_through_them() {
        use declaration::SETTINGS;
        use xcore::settings::{Applies, given};
        SETTINGS.assert_sound();
        assert!(SchematronFactory.open(Applies::Both, &[]).is_ok(), "bare");
        let unread = SchematronFactory
            .open(
                Applies::Receive,
                &[given("reference", "/no/such/invoice.sch")],
            )
            .err()
            .expect("a file that cannot be read should be refused");
        assert!(
            unread.message.contains("/no/such/invoice.sch"),
            "{}",
            unread.message
        );
        let refused = SchematronFactory
            .open(Applies::Send, &[given("unheard_of", "x")])
            .err()
            .expect("an unknown setting should be refused");
        assert!(
            refused.message.contains("unheard_of"),
            "{}",
            refused.message
        );
    }
}
