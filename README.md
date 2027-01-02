# xmip-core-contract-schematron

The Schematron content contract, a technology of
[xmip-core-contract](https://github.com/xmip-io/xmip-core-contract).

Two claims. **Well-formedness is a given**: the Stream parses as XML
(Extensible Markup Language). **Conformance once a Schematron document is
bound**: every Stream is held to its rules, and each assertion that fires is
reported with the words its author wrote and the XPath of where it fired.

Schematron is how the XML business world states rules over and above structure:
Peppol's Business Interoperability Specifications and the Universal Business
Language (UBL) in e-invoicing, ISO 20022 payments, Health Level Seven's
Clinical Document Architecture. ISO Schematron is read whole, `phase`,
`let`, `include`, `extends`, abstract patterns and `value-of` among it, by the
estate's XML engine (ADR-0042, amendment 2026-12-29), once the estate's one XML
reader (`xmip-core-library-codec`) has held the document well-formed. The
document's `queryBinding` says what its expressions are: `xslt`, or none, for
XPath 1.0, `xslt2` for 2.0 and `xslt3` for 3.1. Every expression compiles when
the document is bound, so a bad one, or one using a prefix no `ns` binds,
refuses it there. An assertion is as severe as its author marked it, in its
`flag`, `role` or `severity`, else in its rule's: `warning` and `information` are
said and refuse nothing, and `fatal`, `error` and no mark refuse (ADR-0042,
amendment 2027-01-02). What the document includes, and what its rules read with
`document()`, comes from its own folder and below, never from elsewhere and
never over a network (ADR-0045).

## The declaration

`src/declaration.rs`: `SETTINGS`, `reference`, the path of the Schematron
rules documents are held to, and `NAME`, `schematron`, the word a Validate
step's `format` names it by ([Adding a
contract](../doc/adding-a-contract.md#the-declaration)).

## Verification

The included workflow is manual-only and calls the versioned shared workflow at
`xmip-io/.github@v1`.
