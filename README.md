# **Exchange**

**Plane / Owner** - Exchange plane, owner `Exchange`: owns the Element-agnostic
export declarations, their resolution and their publication; it reads every
Element's `Configuration/Source/Assembly.rs` as source and never imports another
Element's crate.

> **Every Element already declares its Composite assembly, but the declarations
> are compile-time only and their `Requires` are never resolved. Exchange turns
> those declarations into one versioned export registry without making any
> Element depend on another.**

_"One envelope, many dialects."_

## Overview

**Exchange** is the construction/export plane for the **Land** Code Editor. It
scans each Element's `Element_Assembly!` declaration, projects it into
`Composite::Vocabulary::Export::Export::Struct` records under the Element's
`<element>.assembly` dialect,
resolves `Requires` against `Provides` and writes the records into the shared
`Export` family of the Knowledge store.

The tree has 17 Elements; twelve declare a `Configuration/Source/Assembly.rs`
and the first projection covers all twelve. `Cocoon`, `Sky`, `Water`, `Wind` and
`Worker` do not declare an `Assembly.rs` (`Water` is the research/TypeScript
Element), so they are not projected yet.

The twelve declarations plus custom dialects currently project to 13 capability
records, 79 material records (92 assembly exports) and 18 dialect operation
records (110 exports in total), with 35 unresolved requirements (17 from the
assemblies and 18 from custom operation payloads) across the three host keys
`clock`, `filesystem` and `socket`:

- one `capability` operation per `Provides` key (`Element/Key`);
- one `material` operation per material (`Element/Name`), with the
  `Division/Operation` address and its input/output pair;
- one `<element>.assembly@0.1` dialect per Element, declaring the `capability`
  and `material` operations;
- custom `Export.rs` dialects such as `rest.schema@0.1` and
  `common.contract@0.1` for exports beyond the Assembly capabilities;
- custom `Export.ts` dialects for the TypeScript Elements (`cocoon.ext-host`,
  `sky.workbench`, `wind.ui`, `worker.task`) and `water.parity` for Water;
- one `Composite/Dialect` operation record per custom dialect operation
  (`Rest/schema`, `Water/route`, `Sky/channel`, ...), carrying the payload
  declared by its optional `EXPORTS` constant (empty lists where no payload is
  declared);
- the report names every unresolved requirement (`clock`, `filesystem`, `socket`
  today) instead of hiding it.

The dialect catalog covers all 17 Elements: 12 assembly dialects plus 7 custom
dialects (`rest.schema`, `common.contract`, `water.parity`, `cocoon.ext-host`,
`sky.workbench`, `wind.ui`, `worker.task`).

The same counts and rows are emitted by Exchange itself into
`Configuration/Generated/Catalog.json` with `Exchange Catalog --Root <Land>`:
the counts above, one row per Element with its capability and material rows, and
one row per custom dialect with its projected `EXPORTS` payloads. `Summary`
prints the same counts, and `Test/Exchange.rs` fails when the checked-in file is
stale or when a pinned count drifts.

## Generation catalog

Exchange also owns the derived cross-Element generation catalog.
`Element/Maintain/Model/Generation.json` is the single generator registry (owner
rows plus `ID`/`Owner`/`Producer`/`Source`/`Status`/`Outputs` rows); Exchange
reads it as data, validates it against its own assembly and custom dialect scan
and projects it into `Configuration/Generated/Generation.json` with
`Exchange Generation --Root <Land>`:

- one owner row per registry owner (`name`, `root`, `provides`, the owner's
  scanned `dialects` and its `generators` count), sorted by owner name;
- one generator row per registry row (`id`, `owner`, `producer`, `source`,
  `status`, `outputs`), sorted by generator id;
- counts for owners, generators, outputs, the `registered`, `migrated`, `legacy`
  and `retired` statuses, and the owner dialects.

At HEAD the projection covers 4 owners, 31 generators, 87 outputs (4
`Registered`, 1 `Migrated`, 26 `Legacy`) and 5 owner dialects. The validation
refuses a duplicate owner or generator id, an owner whose root is not
`Element/<Name>`, is missing or has no scanned assembly or custom dialect, a
generator with an unknown owner or status or a source outside its owner root,
and a malformed output path (anything outside a known `Element/<Element>/` tree
or `Target/`, or a malformed `#Section`) or a duplicate output that the registry
`Overlaps` does not allowlist. The registry stays owned by Maintain: Exchange
never imports Maintain and keeps no second generator list. `Catalog.json` and
its pins are unchanged by this projection.

## Payload declarations

Each custom dialect declaration keeps its `DIALECT` constant and may add one
`EXPORTS` constant with one record per operation:

```text
operation|inputs|outputs|requires|provides
```

Records are separated by `;`, and each list field is comma-separated (an empty
field is an empty list). A Rust declaration is a string literal:

```rust
pub const DIALECT:&str = "rest.schema@0.1|schema,protocol";
pub const EXPORTS:&str = "schema|rest.request|rest.schema|filesystem|rest-schema;protocol|rest.schema|rest.protocol|filesystem|rest-protocol";
```

A decomposed Rust declaration may instead declare `pub mod DIALECT;` and
`pub mod EXPORTS;`, with `Export/DIALECT.rs` and `Export/EXPORTS.rs` holding the
nameless `pub const Const` string literals.

A TypeScript declaration is a double-quoted string (the value may wrap after
`=`):

```ts
export const DIALECT = "cocoon.ext-host@0.1|protocol,relay,service";
export const EXPORTS =
	"protocol|cocoon.protocol|cocoon.protocol|socket|cocoon-protocol";
```

A decomposed TypeScript declaration may re-export
`export { default as DIALECT } from "./Export/DIALECT.js"` (and the same for
`EXPORTS`); Exchange resolves the `.ts` leaf and reads its default string.

Rules:

- `EXPORTS` is optional; a missing constant or an operation without a record
  projects with empty inputs, outputs, requires and provides.
- A record MUST have exactly five `|` fields. A malformed record, a duplicate
  operation, a duplicate list entry, or an operation outside `DIALECT` is
  refused.
- Tokens are trimmed around fields and commas; whitespace inside a token is
  refused. List entries MUST be non-empty and unique.
- The projected schema stays `Composite/Dialect` and the version is the
  dialect's version; payloads do not declare a separate schema or version yet.

## Key Components

| Component       | Path                                      | Description                                                                                                            |
| --------------- | ----------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| Library Entry   | `Configuration/Source/Library.rs`         | Declares the modules and the version constant.                                                                         |
| Binary Entry    | `Configuration/Source/Main.rs`            | Parses the CLI and dispatches through `CLI::Run::Fn`.                                                                  |
| Assembly        | `Configuration/Source/Assembly.rs`        | Exchange's own Composite assembly.                                                                                     |
| Atlas           | `Configuration/Source/Atlas.rs`           | Ingests the tree into the nested `Composite::Structure::Atlas::Atlas::Struct` graph.                                   |
| Checks          | `Configuration/Source/Checks.rs`          | Generates compatibility and conformance checks from the current codebase.                                              |
| Recurse         | `Configuration/Source/Recurse.rs`         | Reverse-projects a proposal and reads its placement, reuse and conflicts.                                              |
| CLI             | `Configuration/Source/CLI/`               | `Scan`, `Project`, `Dialects`, `Atlas`, `Recurse`, `Resolve`, `Publish`, `Catalog`, `Generation`, `Summary`.           |
| Declare         | `Configuration/Source/Declare.rs`         | Parses one `Element_Assembly!` declaration with `syn`.                                                                 |
| Dialects        | `Configuration/Source/Dialects.rs`        | Builds the assembly and custom dialect catalog and checks every export.                                                |
| Scan            | `Configuration/Source/Scan.rs`            | Finds and parses every Element `Assembly.rs` (standard or `Runtime/Assembly.rs`).                                      |
| Project         | `Configuration/Source/Project.rs`         | Projects declarations into `Composite::Vocabulary::Export::Export::Struct` records.                                    |
| Resolve         | `Configuration/Source/Resolve.rs`         | Matches `Requires` against `Provides`; reports misses.                                                                 |
| Publish         | `Configuration/Source/Publish.rs`         | Writes exports to `Store::Interface::Export` and dialects to `Store::Interface::Dialect`.                              |
| Catalog         | `Configuration/Source/Catalog.rs`         | Builds the catalog summary, renders its JSON and writes `Configuration/Generated/Catalog.json`.                        |
| Catalog JSON    | `Configuration/Generated/Catalog.json`    | Generated catalog counts, per-Element capability/material rows and custom `EXPORTS` payloads; never edited by hand.    |
| Generation      | `Configuration/Source/Generation.rs`      | Derives the generation catalog from the Maintain registry, validates it against the scan and writes `Generation.json`. |
| Generation JSON | `Configuration/Generated/Generation.json` | Generated owner and generator rows derived from `Element/Maintain/Model/Generation.json`; never edited by hand.        |

## Atlas nodes

An Element may add `AtlasNodes.rs` or `AtlasNodes.ts` with a `NODES` string of
`Composite::Structure::Atlas::Node::Struct::Text` lines (`id|kind|parent|k=v,...`). Exchange scans
each node file into the Atlas and the root's parent is the source file node, so
semantic nodes connect to source. Rest's Watch machine and Mountain's Wiring
graph carry node files cross-checked by their own tests. Store families and
Exchange's dialect/export catalog are generated directly from
`Store::Foundation::Family::All::Fn()` and the catalog, so they have no
node-file copy.

## Proposals and Recurse

A proposal file describes a feature idea in the same vocabulary:

```text
Proposal|<id>|<owner>|<title>
Intent|<what the idea is for>
Dialect|<name>@<version>|<ops>
Export|<Composite::Vocabulary::Export::Export::Struct text>
Node|<Composite::Structure::Atlas::Node::Struct text>
Constraint|<free-form constraint>
```

`Exchange Recurse` projects proposals backwards against the current dialect
catalog, projected exports, Store families and Element Atlas nodes. With
`--Proposal <file>` it reads one file; without it, it reads every
`Element/Exchange/Proposal/*.proposal`. It prints:

- `Placement`: `keep-local`, `substrate`, `element`, `store-family`,
  `mlir-guard`, `state-machine` or `mlir-component`;
- `Reuse`, `Overlap`, `Conflict`, `Additions`, `Unresolved`, `Impact`;
- `Checks`: the concrete generated checks (`Check|<id>` lines) and a reading
  digest.

See `Proposal/*.proposal` for examples covering the guard, state-machine,
mlir-component and store-family placements. `Exchange Publish` also writes
proposals to `Store::Interface::Proposal` and readings to
`Store::Interface::Reading`. Lifecycle
decisions and owner routing are later layers.

## Usage

```bash
Exchange Scan --Root <Land>
Exchange Project --Root <Land>
Exchange Dialects --Root <Land>
Exchange Atlas --Root <Land>
Exchange Recurse --Root <Land>
Exchange Recurse --Proposal <file> --Root <Land>
Exchange Resolve --Root <Land>
Exchange Publish --Root <Land> --Store <Knowledge.redb>
Exchange Catalog --Root <Land>
Exchange Generation --Root <Land>
Exchange Summary --Root <Land>
```

A bare `Exchange` invocation runs `Summary`. `Publish` defaults the store to
`<Root>/Target/Knowledge.redb`. `Catalog` rewrites
`<Root>/Element/Exchange/Configuration/Generated/Catalog.json` only when the
rendered bytes differ. `Generation` rewrites
`<Root>/Element/Exchange/Configuration/Generated/Generation.json` from the
Maintain registry after validating it against the Exchange scan.

## Limits

- Reads the standard `Configuration/Source/Assembly.rs` (or
  `Configuration/Source/Runtime/Assembly.rs`) and Element
  `Export.rs`/`Export.ts` declarations (including a `Runtime/` category path)
  plus their decomposed `DIALECT`/`EXPORTS` module leaves.
- Custom dialect operation payloads come from the optional `EXPORTS` constant;
  operations without a record project with empty
  inputs/outputs/requires/provides, and there is no per-operation schema or
  version yet.
- The TypeScript payload parser accepts only double-quoted
  `export const EXPORTS = "..."` constants (the value may wrap after `=`) or a
  `default as EXPORTS` re-export whose leaf holds a double-quoted default
  string (no template literals or escapes).
- `Cocoon`, `Sky`, `Water`, `Wind` and `Worker` have no `Assembly.rs`; their
  custom dialects are projected as `Composite/Dialect` operations, with no
  Assembly-derived capabilities or materials.
- `Atlas` is structural plus declaration-level; its semantic layers are the
  Exchange dialect/export catalog, Store families, and Element Atlas node files
  (currently Rest's Watch machine and Mountain's Wiring graph). A Rust/TS parse
  failure keeps the file node and skips its declarations.
- The first pass treats provided keys as global capabilities; versioned
  compatibility and host-level providers are later policy.
- `Recurse` reads catalogs, exports, Store families and Element Atlas nodes, not
  the full file/declaration Atlas. `Publish` persists proposals to
  `Store::Interface::Proposal` and readings to `Store::Interface::Reading`;
  decisions, lifecycle and
  owner routing are later layers.
- `Generation` reads only `Element/Maintain/Model/Generation.json` and checks
  output paths without requiring build-time `Target/` outputs to exist; Maintain
  owns findings, the splice allowlist and generator discovery.
- The CLI prints human-readable lines; `Catalog` and `Generation` write the
  deterministic JSON artifacts to `Configuration/Generated/Catalog.json` and
  `Configuration/Generated/Generation.json`, and no other verb emits JSON yet.

## Testing

```bash
cargo test -p Exchange --offline
```

`Test/Exchange/Summary/Catalog/CatalogSummaryMatchesTheGeneratedFile.rs`
compares the checked-in `Configuration/Generated/Catalog.json` with the live
summary. After changing an assembly, a custom dialect or a requirement edge,
regenerate the file with `Exchange Catalog --Root <Land>` and update the pinned
counts in
`Test/Exchange/Summary/Catalog/CatalogSummaryPinsTheCountsAndRows.rs` together
with the README.

`Test/Exchange/Summary/Generation/GenerationSummaryMatchesTheGeneratedFile.rs`
compares the checked-in `Configuration/Generated/Generation.json` with the live
projection, and
`Test/Exchange/Summary/Generation/GenerationSummaryValidatesTheRegistryAgainstTheScan.rs`
pins the owner, generator, output, status and dialect counts. After changing
the Maintain generation registry, regenerate the file with
`Exchange Generation --Root <Land>` and update the pinned counts in
`Test/Exchange/Summary/Generation/GenerationSummaryValidatesTheRegistryAgainstTheScan.rs`
together with the README.
