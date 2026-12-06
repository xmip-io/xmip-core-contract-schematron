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
Clinical Document Architecture. `src/rules.rs`
lists the ISO Schematron subset read; a document outside it is refused when
bound, by name. The Schematron document is read by the estate's one XML
reader (`xmip-core-library-codec`), and so is a document the bare contract
holds to well-formedness. XPath is 1.0, the estate's one XPath, the `xpath`
path technology (`xmip-core-path-xpath`): every expression compiles when the
document is bound, so a bad one, or one using a prefix no `ns` binds, refuses
it there, and is built once more on each thread on its first check, because a
compiled XPath cannot move between threads; every later check on that thread
reuses it.

## The declaration

`src/declaration.rs`: `SETTINGS`, `reference`, the path of the Schematron
rules documents are held to, and `NAME`, `schematron`, the word a Validate
step's `format` names it by ([Adding a
contract](../doc/adding-a-contract.md#the-declaration)).

## Verification

The included workflow is manual-only and calls the versioned shared workflow at
`xmip-io/.github@v1`.
