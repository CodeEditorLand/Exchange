# [Exchange][Exchange] 🔁 - Element-Agnostic Export Plane

[Exchange][Exchange] 🔁 is the Element-agnostic export plane of CodeEditorLand's
Land. It scans each Element's Composite assembly as source, projects
`Composite::Vocabulary::Export::Export::Struct` records under
`<element>.assembly` dialects, resolves `Requires` against `Provides`, and
publishes the `Store::Interface::Export` family. It never imports another
Element's crate.

Refer to [Architecture.md](./Architecture.md) for the layer map and
[DeepDive.md](./DeepDive.md) for module-level details. The Element overview is
in [README.md](../../README.md), and the Land overview is in
[README.md](../../../../README.md).

---

## Table of Contents 📑

1. [Shape](#shape)
2. [Source Map](#source-map)
3. [Boundaries](#boundaries)
4. [Commands and Checks](#commands-and-checks)
5. [Related Documentation](#related-documentation)

---

## Shape 🧭

- **One plane, many dialects.** [Exchange][Exchange] 🔁 reads every Element's
  `Configuration/Source/Assembly.rs` (or
  `<Element>/Configuration/Source/Runtime/Assembly.rs`) as source with `syn` and
  never imports another Element's crate. It projects
  `Composite::Vocabulary::Export::Export::Struct` records under
  `<element>.assembly` dialects, matches `Requires` against `Provides`, and
  publishes the `Store::Interface::Export` family.
- **Coverage.** Land has 17 Elements. Twelve declare an assembly: [Air][Air] 🪁,
  Cache, [Common][Common] 🧑🏻‍🏭, [Echo][Echo] 📣, [Exchange][Exchange] 🔁,
  [Grove][Grove] 🌳, [Maintain][Maintain] 💪🏻, [Mist][Mist] 🌫️,
  [Mountain][Mountain] ⛰️, [Rest][Rest] ⛱️, [SideCar][SideCar] 🚃 and
  [Vine][Vine] 🌿. [Cocoon][Cocoon] 🦋, [Sky][Sky] 🌌, [Water][Water] 💧,
  [Wind][Wind] 🍃 and [Worker][Worker] 🍩 declare no `Assembly.rs`; their custom
  dialects are projected as `Composite/Dialect` operations.
- **Catalog.** The dialect catalog covers all 17 Elements with 19 dialects: 12
  assembly dialects plus 7 custom dialects (`rest.schema`, `common.contract`,
  `water.parity`, `cocoon.ext-host`, `sky.workbench`, `wind.ui`, `worker.task`).
  The projection covers 13 capability records, 79 material records (92 assembly
  exports), 18 custom dialect operation records (110 exports in total), and 35
  unresolved requirements (17 assembly + 18 custom) across the host keys
  `clock`, `filesystem` and `socket`.
- **Generation catalog.** [Exchange][Exchange] 🔁 reads the
  [Maintain][Maintain] 💪🏻 generation registry at
  `Element/Maintain/Model/Generation.json` as data, validates it against the
  assembly and custom dialect scan, and projects
  `Configuration/Generated/Generation.json`: 4 owners, 31 generators, 87 outputs
  (4 `Registered`, 1 `Migrated`, 26 `Legacy`, 0 `Retired`) and 5 owner dialects.
- **Artifacts.** `Configuration/Generated/Catalog.json` and
  `Configuration/Generated/Generation.json` are deterministic projections
  written by `Exchange Catalog --Root <Land>` and
  `Exchange Generation --Root <Land>`. Neither is edited by hand.
- **CLI.** Ten PascalCase verbs: `Scan`, `Project`, `Dialects`, `Atlas`,
  `Recurse`, `Resolve`, `Publish`, `Catalog`, `Generation` and `Summary`. A bare
  invocation runs `Summary`.
- **Build.** [Exchange][Exchange] 🔁 is a Rust Element with an
  [`Exchange`][Exchange] 🔁 library and binary target, built in the Land
  workspace. Land builds are single-Variant via
  `Maintain Build --Variant <name>`. [Exchange][Exchange] 🔁 carries no shell
  script; its build script is `Configuration/Build.rs`.

---

## Source Map 🗺️

| Path                                      | Role                                                                                                                                                          |
| ----------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Configuration/Source/Library.rs`         | Crate root: declares the modules and the `Version` constant (`CARGO_PKG_VERSION`).                                                                            |
| `Configuration/Source/Main.rs`            | Binary entry: `Hosted::CLI_Main!(CLI)` parses and dispatches the PascalCase verb surface.                                                                     |
| `Configuration/Source/Assembly.rs`        | [Exchange][Exchange] 🔁's own Composite assembly: five materials, requires `filesystem`, provides `exchange`.                                                  |
| `Configuration/Source/Scan.rs`            | Finds and parses every Element `Assembly.rs` (standard or `Runtime/` category path).                                                                          |
| `Configuration/Source/Declare.rs`         | Parses one `Element_Assembly!` declaration with `syn`; reads `DIALECT`, `EXPORTS` and `NODES` constants.                                                      |
| `Configuration/Source/Dialects.rs`        | Builds the assembly and custom dialect catalog and checks every export against it.                                                                            |
| `Configuration/Source/Project.rs`         | Projects declarations and custom dialect operations into `Composite::Vocabulary::Export::Export::Struct` records.                                             |
| `Configuration/Source/Resolve.rs`         | Matches `Requires` against `Provides`; reports misses.                                                                                                        |
| `Configuration/Source/Publish.rs`         | Writes exports, dialects, proposals and readings to the Knowledge store families.                                                                             |
| `Configuration/Source/Catalog.rs`         | Builds the catalog summary, renders its JSON and writes `Configuration/Generated/Catalog.json`.                                                               |
| `Configuration/Source/Generation.rs`      | Derives the generation catalog from the [Maintain][Maintain] 💪🏻 registry, validates it against the scan and writes `Configuration/Generated/Generation.json`. |
| `Configuration/Source/Atlas.rs`           | Ingests the tree into the nested `Composite::Structure::Atlas::Atlas::Struct` graph.                                                                          |
| `Configuration/Source/Checks.rs`          | Generates compatibility, conformance and atlas checks from the current codebase.                                                                              |
| `Configuration/Source/Recurse.rs`         | Reverse-projects a proposal and reads its placement, reuse and conflicts.                                                                                     |
| `Configuration/Source/CLI/`               | `Root`, `Verb`, `Run` and `Version`; `Run/Inspect/*` read-only verbs and `Run/Artifact/*` artifact verbs.                                                     |
| `Configuration/Build.rs`                  | Build script: emits the package version and build identity through `Identity::Emit::Standard::Fn`.                                                            |
| `Configuration/Generated/Catalog.json`    | Generated catalog counts, per-Element capability/material rows and custom `EXPORTS` payloads; never edited by hand.                                           |
| `Configuration/Generated/Generation.json` | Generated owner and generator rows derived from the [Maintain][Maintain] 💪🏻 registry; never edited by hand.                                                   |
| `Cargo.toml`                              | Package manifest, library/binary targets and seven test targets.                                                                                              |
| `Test/`                                   | Rust test gates: 61 files across seven targets.                                                                                                               |
| `Proposal/`                               | Checked-in proposal examples (`Example`, `Family`, `StateMachine`, `Wiring`).                                                                                 |
| `Source/Template.rs`                      | Element index-card template scanned by [Maintain][Maintain] 💪🏻's `Grammar::Template!`.                                                                        |
| `README.md`                               | Element overview.                                                                                                                                             |

---

## Boundaries 🧱

- **No Element imports.** [Exchange][Exchange] 🔁 reads each Element's
  `Assembly.rs`, `Export.rs`/`Export.ts`, `AtlasNodes.rs`/`.ts` and `NODES`
  constants as source. It never imports or compiles another Element's crate.
- **[Maintain][Maintain] 💪🏻 owns the generation registry.** The registry at
  `Element/Maintain/Model/Generation.json` (Land-root relative) is
  [Maintain][Maintain] 💪🏻's data. [Exchange][Exchange] 🔁 validates and projects
  it and keeps no second generator list; findings, the splice allowlist and
  generator discovery stay with [Maintain][Maintain] 💪🏻.
- **[Rest][Rest] ⛱️ owns the compiled VS Code tree.** There is no Output
  Element. [Exchange][Exchange] 🔁 does not touch the compiled tree; it scans
  declarations and projects export records.
- **Store families.** [Exchange][Exchange] 🔁 publishes
  `Store::Interface::Export`, `Store::Interface::Dialect`,
  `Store::Interface::Proposal` and `Store::Interface::Reading`. The Store crate
  owns the schemas and the write validation.
- **Land contracts.** Land telemetry is OTLP-only and dev-opt-in, span
  timestamps are Unix-epoch nanoseconds. [Exchange][Exchange] 🔁 itself carries
  no telemetry code. The [Vine][Vine] 🌿 gRPC contract is loopback-only,
  token-authenticated and optionally TLS-wrapped; [Exchange][Exchange] 🔁 does
  not link [Vine][Vine] 🌿.
- **Builds.** Land selects a shell variant through
  `Maintain Build --Variant <name>` or a profile through
  `Maintain Build --Profile <name>`; each Element keeps its own build/smoke
  scripts (`prepublishOnly.sh`, and `Run.sh` where present), and
  [Exchange][Exchange] 🔁 carries none.

---

## Commands and Checks ⚙️

| Verb         | Behaviour                                                                                                                                                   |
| ------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Scan`       | List every Element assembly found under the root.                                                                                                           |
| `Project`    | Project every assembly and custom dialect into export records and print the counts.                                                                         |
| `Dialects`   | List every assembly and custom dialect and its operations.                                                                                                  |
| `Atlas`      | Ingest the tree into the nested atlas and print node count, maximum depth and digest.                                                                       |
| `Recurse`    | Reverse-project one proposal (`--Proposal <file>`) or every proposal under the root.                                                                        |
| `Resolve`    | Match `Requires` against `Provides` and print every link and miss.                                                                                          |
| `Publish`    | Scan, project, check and publish dialects, exports, proposals and readings to a Knowledge store (`--Store <file>`, default `<Root>/Target/Knowledge.redb`). |
| `Catalog`    | Write `Configuration/Generated/Catalog.json`.                                                                                                               |
| `Generation` | Write `Configuration/Generated/Generation.json`.                                                                                                            |
| `Summary`    | Print the combined counts and unresolved keys.                                                                                                              |

**Usage:**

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

`Catalog` rewrites `Configuration/Generated/Catalog.json` only when the rendered
bytes differ. `Generation` rewrites `Configuration/Generated/Generation.json`
after validating the [Maintain][Maintain] 💪🏻 registry against the scan.
`Publish` defaults the store to `<Root>/Target/Knowledge.redb`.

### Checks ✅

`Configuration/Source/Checks.rs` generates checks from the current codebase in
memory: four compatibility checks per dialect (self, minor bump, patch bump and
major bump), one conformance check per export, and one atlas check per node,
with coverage gates for dialects, exports and nodes. No test file is written and
no store is opened. The gates live in
`Test/GeneratedChecks/GeneratedCompatibilityChecksCoverEveryDialect.rs` and
`Test/GeneratedChecks/GeneratedConformanceChecksCoverEveryExport.rs`.

---

## Related Documentation 📖

- [Architecture.md](./Architecture.md) - layer map, scan-to-publish flow and the
  generation catalog.
- [DeepDive.md](./DeepDive.md) - module contracts, data shapes and gates.
- [README.md](../../README.md) - [Exchange][Exchange] 🔁 Element overview.
- [README.md](../../../../README.md) - Land overview and Element index.
- [Maintain][Maintain] 💪🏻 - generation registry owner.
- [Rest][Rest] ⛱️ - compiled VS Code tree owner.

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Exchange) |
[Report an Issue](https://github.com/CodeEditorLand/Exchange/issues)

---

## Reference Links 🔗

[Air]: https://GitHub.Com/CodeEditorLand/Air
[Cache]: https://GitHub.Com/CodeEditorLand/Cache
[Cocoon]: https://GitHub.Com/CodeEditorLand/Cocoon
[Common]: https://GitHub.Com/CodeEditorLand/Common
[Echo]: https://GitHub.Com/CodeEditorLand/Echo
[Editor]: https://GitHub.Com/DependencyCodeEditorLand/Editor
[Exchange]: https://GitHub.Com/CodeEditorLand/Exchange
[Grove]: https://GitHub.Com/CodeEditorLand/Grove
[Land]: https://GitHub.Com/CodeEditorLand/Land
[Maintain]: https://GitHub.Com/CodeEditorLand/Maintain
[Mist]: https://GitHub.Com/CodeEditorLand/Mist
[Mountain]: https://GitHub.Com/CodeEditorLand/Mountain
[Rest]: https://GitHub.Com/CodeEditorLand/Rest
[SideCar]: https://GitHub.Com/CodeEditorLand/SideCar
[Sky]: https://GitHub.Com/CodeEditorLand/Sky
[Vine]: https://GitHub.Com/CodeEditorLand/Vine
[Water]: https://GitHub.Com/CodeEditorLand/Water
[Wind]: https://GitHub.Com/CodeEditorLand/Wind
[Worker]: https://GitHub.Com/CodeEditorLand/Worker
