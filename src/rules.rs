//! ISO Schematron (ISO/IEC 19757-3), compiled once when it is bound, and a
//! document held to it: the language whole, `phase`, `let`, `include`,
//! `extends`, abstract patterns and `value-of` among it, by the estate's
//! XML engine.
//!
//! The schema's `queryBinding` says what its expressions are: `xslt`, or
//! none, for `XPath` 1.0, `xslt2` and `xslt3` for 2.0 and 3.1. An expression
//! that does not compile, or uses a prefix no `ns` binds, refuses the whole
//! schema when it is bound.
//!
//! What a schema includes, and what its rules read with `document()`, comes
//! from the schema's own folder and below; nothing else is read, and nothing
//! over a network (ADR-0045).
//!
//! An issue's `code` is the assertion's `id` when it has one, else `assert` or
//! `report`; its `message` is the assertion's own text, what it computes put
//! in; its `path` is where the rule fired, `XPath`-style; its severity is what
//! its author marked it with (`severity`).

use std::borrow::Cow;
use std::path::Path;
use std::sync::Arc;

use codec::xml::model;
use contract::{ContractError, ValidationIssue};
use xcore::Severity;
use xml_engine::schematron::{Finding, FindingKind, Schema, Validation};
use xml_engine::{Document, EvaluationLimits, Resources};

use crate::place::Places;

/// One bound Schematron, compiled.
#[derive(Debug)]
pub struct Rules {
    compiled: Schema,
    /// What the rules may read beside the document.
    beside: Arc<Resources>,
}

impl Rules {
    /// The Schematron document `text`, read from the file `place` where it
    /// has one: without, it reads no other.
    ///
    /// # Errors
    /// Not well-formed, no Schematron, or one whose expressions do not
    /// compile.
    pub fn parse(text: &str, place: Option<&Path>) -> Result<Self, ContractError> {
        let mut beside = Resources::new();
        if let Some(place) = place {
            let place = std::path::absolute(place).map_err(refused)?;
            if let Some(folder) = place.parent() {
                beside.allow_files_below(folder).map_err(refused)?;
            }
        }
        let beside = Arc::new(beside);
        let document = model::own(text, place).map_err(refused)?;
        let compiled = Schema::builder()
            .resources(Arc::clone(&beside))
            .compile(&document.root())
            .map_err(refused)?;
        Ok(Self { compiled, beside })
    }

    #[must_use]
    pub fn title(&self) -> Option<&str> {
        self.compiled.title()
    }

    /// Every assertion that fires over `document`, parsed of `text`.
    ///
    /// # Errors
    /// A rule could not be judged over this document.
    pub fn check(
        &self,
        document: &Document,
        text: &str,
    ) -> Result<Vec<ValidationIssue>, ContractError> {
        let limits = EvaluationLimits::default().max_steps(model::steps(text, 10_000));
        let report = Validation::new(&self.compiled)
            .resources(Arc::clone(&self.beside))
            .limits(limits)
            .run(&document.root())
            .map_err(unjudged)?;
        // A rule whose context failed judged nothing: that is not a document
        // that holds.
        if let Some(warning) = report.warnings().first() {
            return Err(unjudged(warning));
        }
        let mut places = Places::default();
        Ok(report
            .findings()
            .iter()
            .map(|finding| issue(finding, &mut places))
            .collect())
    }
}

/// The issue `finding` is where it fired, coded by its `id`, else by what it
/// is.
fn issue(finding: &Finding, places: &mut Places) -> ValidationIssue {
    let code: Cow<'static, str> = match (finding.id(), finding.kind()) {
        (Some(id), _) => id.to_string().into(),
        (None, FindingKind::SuccessfulReport) => "report".into(),
        (None, _) => "assert".into(),
    };
    let message = finding.message();
    let message = message.split_whitespace().collect::<Vec<_>>().join(" ");
    ValidationIssue::at(code, message, places.of(finding.node())).marked(severity(finding))
}

/// What the author marked `finding` as, in its `flag`, `role` or `severity`,
/// where a schema tells errors from warnings, else in its rule's: an error
/// where neither says a word known here.
fn severity(finding: &Finding) -> Severity {
    let rule = finding.rule();
    let own = finding.role().into_iter().chain(finding.severity());
    marked(own.chain(finding.flags().iter().map(String::as_str)))
        .or_else(|| {
            let flags = rule.flags().iter().map(String::as_str);
            marked(rule.role().into_iter().chain(flags))
        })
        .unwrap_or(Severity::Error)
}

/// The most severe that one of `words` names, or none.
fn marked<'a>(words: impl Iterator<Item = &'a str>) -> Option<Severity> {
    const WORDS: [(Severity, &[&str]); 3] = [
        (Severity::Error, &["fatal", "error"]),
        (Severity::Warning, &["warning", "warn"]),
        (Severity::Information, &["information", "info"]),
    ];
    let named = |word: &str| {
        WORDS.iter().position(|(_, known)| {
            known
                .iter()
                .any(|known| word.trim().eq_ignore_ascii_case(known))
        })
    };
    let most = words.filter_map(named).min()?;
    WORDS.get(most).map(|(severity, _)| *severity)
}

fn refused(reason: impl std::fmt::Display) -> ContractError {
    ContractError::new(format!("rules refused: {reason}"))
}

fn unjudged(failed: impl std::fmt::Display) -> ContractError {
    ContractError::new(format!("rule evaluation failed: {failed}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(body: &str) -> Result<Rules, ContractError> {
        let text = format!("<schema xmlns='http://purl.oclc.org/dsdl/schematron'>{body}</schema>");
        Rules::parse(&text, None)
    }

    fn checked(rules: &Rules, document: &str) -> Result<Vec<ValidationIssue>, ContractError> {
        let read =
            model::sent(document).map_err(|refused| ContractError::new(refused.to_string()))?;
        rules.check(&read, document)
    }

    fn fired(rules: &Rules, document: &str) -> Vec<(String, String)> {
        checked(rules, document)
            .expect("the rules should evaluate over the document")
            .into_iter()
            .map(|issue| (issue.message, issue.path.unwrap_or_default()))
            .collect()
    }

    #[test]
    fn what_was_refused_until_2026_12_29_is_read() {
        let rules = rules(
            "<let name='most' value='100'/>\
             <pattern abstract='true' id='bounded'><rule context='$what'>\
             <assert test='sum($part) &lt;= $most'>At most <value-of select='$most'/>, \
             not <value-of select='sum($part)'/>.</assert></rule></pattern>\
             <pattern is-a='bounded'><param name='what' value='order'/>\
             <param name='part' value='line/@amount'/></pattern>",
        )
        .expect("the rules should bind");
        assert_eq!(fired(&rules, "<order><line amount='70'/></order>"), []);
        let over = "<order><line amount='70'/><line amount='50'/></order>";
        assert_eq!(
            fired(&rules, over),
            [("At most 100, not 120.".to_string(), "/order".to_string())]
        );
    }

    #[test]
    fn a_finding_is_as_severe_as_its_author_marked_it() {
        for (rule, assertion, expected) in [
            ("", "", Severity::Error),
            ("", "flag='fatal'", Severity::Error),
            ("", "flag='warning'", Severity::Warning),
            ("", "role='WARN'", Severity::Warning),
            ("", "severity='warning'", Severity::Warning),
            ("", "role='information'", Severity::Information),
            ("", "flag='BR-01 warning'", Severity::Warning),
            ("", "flag='warning fatal'", Severity::Error),
            ("", "flag='unheard-of'", Severity::Error),
            ("role='warning'", "", Severity::Warning),
            ("flag='warning'", "flag='fatal'", Severity::Error),
        ] {
            let rules = rules(&format!(
                "<pattern><rule context='a' {rule}><assert test='false()' {assertion}>no</assert>\
                 </rule></pattern>"
            ))
            .expect("the rules should bind");
            let issues = checked(&rules, "<a/>").expect("the rules should evaluate");
            assert_eq!(issues[0].severity, expected, "{rule} {assertion}");
        }
    }

    #[test]
    fn an_expression_that_does_not_compile_refuses_the_document() {
        for (context, test) in [("/", "count("), ("inv:Invoice", "true()"), ("a", "$none")] {
            let refused = rules(&format!(
                "<pattern><rule context='{context}'><assert test='{test}'>no</assert></rule></pattern>"
            ))
            .expect_err("it should refuse");
            assert!(
                refused.message.starts_with("rules refused: "),
                "{}",
                refused.message
            );
        }
    }

    #[test]
    fn the_first_matching_rule_in_a_pattern_judges_a_node() {
        let rules = rules(
            "<pattern><rule context=\"item[@kind='a']\"><assert test='false()'>first</assert></rule>\
             <rule context='item'><assert test='false()'>second</assert></rule></pattern>",
        )
        .expect("the rules should bind");
        let expected = [("first", "/r/item[1]"), ("second", "/r/item[2]")];
        assert_eq!(
            fired(&rules, "<r><item kind='a'/><item/></r>"),
            expected.map(|(said, at)| (said.to_string(), at.to_string()))
        );
    }

    #[test]
    fn rules_read_their_own_folder_and_nothing_else() {
        let folder = file::temporary::Folder::new("schematron-beside");
        let own = folder.join("rules");
        std::fs::create_dir_all(&own).expect("the folder should be made");
        std::fs::write(own.join("codes.xml"), "<codes><c>SE</c></codes>").expect("written");
        std::fs::write(folder.join("outside.xml"), "<codes><c>SE</c></codes>").expect("written");
        let held = |codes: &str| {
            let text = format!(
                "<schema xmlns='http://purl.oclc.org/dsdl/schematron' queryBinding='xslt2'>\
                 <pattern><rule context='country'>\
                 <assert test=\". = document('{codes}')//c\">A code.</assert></rule></pattern></schema>"
            );
            let rules = Rules::parse(&text, Some(&own.join("rules.sch")))?;
            let fired = |document: &str| Ok::<_, ContractError>(checked(&rules, document)?.len());
            Ok::<_, ContractError>((
                fired("<country>SE</country>")?,
                fired("<country>XX</country>")?,
            ))
        };
        assert_eq!(held("codes.xml").expect("the codes lie beside"), (0, 1));
        for elsewhere in [
            "../outside.xml",
            "http://example.org/codes.xml",
            "file:///etc/hosts",
        ] {
            assert!(held(elsewhere).is_err(), "{elsewhere}");
        }
    }

    #[test]
    fn very_many_nodes_are_placed_by_counting_their_parent_s_children_once() {
        let rules =
            rules("<pattern><rule context='b'><assert test='false()'>b</assert></rule></pattern>")
                .expect("the rules should bind");
        let fired = fired(&rules, &format!("<a>{}<c/></a>", "<b/>".repeat(20_000)));
        assert_eq!(fired.len(), 20_000);
        assert_eq!(fired[19_999].1, "/a/b[20000]");
    }

    #[test]
    fn a_document_that_is_not_schematron_is_refused() {
        for text in ["<schema/>", "<broken"] {
            assert!(Rules::parse(text, None).is_err());
        }
    }
}
