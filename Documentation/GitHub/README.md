# [`Exchange`][Exchange] 🔁 - Element-Agnostic Export Plane

[`Exchange`][Exchange] 🔁 is the Element-agnostic export plane of
CodeEditorLand's Land. It scans each Element's Composite assembly as source,
projects `Composite::Vocabulary::Export::Export::ExportExport` records under
`<element>.assembly` dialects, resolves `Requires` against `Provides`, and
publishes the `Store::Interface::Export` family. It never imports another
Element's crate.

Refer to [Architecture.md][Architecture] for the layer map and
[DeepDive.md][DeepDive] for module-level details. The Element overview is in
[README.md][ElementREADME], and the Land overview is in [README.md][LandREADME].

---

## Table of Contents 📑

1. [Shape](#shape)
2. [Source Map](#source-map)
3. [Boundaries](#boundaries)
4. [Commands and Checks](#commands-and-checks)
5. [Related Documentation](#related-documentation)

---

## Shape 🧭

- **One plane, many dialects.** [`Exchange`][Exchange] 🔁 reads every Element's
  `Configuration/Source/Assembly.rs` (or
  `<Element>/Configuration/Source/Runtime/Assembly.rs`) as source with `syn` and
  never imports another Element's crate. It projects
  `Composite::Vocabulary::Export::Export::ExportExport` records under
  `<element>.assembly` dialects, matches `Requires` against `Provides`, and
  publishes the `Store::Interface::Export` family.
- **Coverage.** Land has 17 Elements. Eleven declare an assembly on the scanned
  paths: [`Air`][Air] 🪁, [`Cache`][Cache] 📦, [`Common`][Common] 🧑🏻‍🏭 (at
  `Configuration/Source/Runtime/Assembly.rs`), [`Echo`][Echo] 📣,
  [`Exchange`][Exchange] 🔁, [`Grove`][Grove] 🌳, [`Mist`][Mist] 🌫️,
  [`Mountain`][Mountain] ⛰️, [`Rest`][Rest] ⛱️, [`SideCar`][SideCar] 🚃 and
  [`Vine`][Vine] 🌿. [`Maintain`][Maintain] 💪🏻 declares its assembly at
  `Element/Maintain/MaintainDeclaration/Source/Assembly.rs`, outside the paths
  the scan reads, so its declaration is not in the scan. [`Cocoon`][Cocoon] 🦋,
  [`Sky`][Sky] 🌌, [`Wind`][Wind] 🍃 and [`Worker`][Worker] 🍩 declare no
  `Assembly.rs`; their custom dialects are projected as `Composite/Dialect`
  operations. [Water][Water] 💧 is a retired VS Code parity research archive
  excluded from the root Cargo workspace and declares neither an assembly nor a
  custom dialect.
- **Catalog.** The dialect catalog covers 15 of the 17 Elements with 17
  dialects: 11 assembly dialects plus 6 custom dialects (`rest.schema`,
  `common.contract`, `cocoon.ext-host`, `sky.workbench`, `wind.ui`,
  `worker.task`); [Water][Water] 💧 and [`Maintain`][Maintain] 💪🏻 declare no
  scanned dialect. The projection covers 12 capability records, 67 material
  records (79 assembly exports), 15 custom dialect operation records (94 exports
  in total), and 31 unresolved requirements (16 assembly plus 15 custom) across
  the host keys `clock`, `filesystem` and `socket`.
- **Generation catalog.** [`Exchange`][Exchange] 🔁 reads the
  [`Maintain`][Maintain] 💪🏻 generation registry's published
  `Target/Knowledge.redb#DerivedGenerationRegistry` rows as typed data,
  validates them against the assembly and custom dialect scan, and returns the
  typed `Generation::Model::Summary` in memory: 3 owners, 39 generators, 197
  outputs (16 `Registered`, 1 `Migrated`, 22 `Legacy`, 0 `Retired`) and 4 owner
  dialects.
- **No JSON artifacts.** The catalog and generation summaries are typed
  `Catalog::Model::Summary` and `Generation::Model::Summary` values returned in
  memory by `Catalog::Fn` and `Generation::Fn`; `Exchange Catalog --Root <Land>`
  and `Exchange Generation --Root <Land>` print them. No `Generated/*.json` file
  is emitted or read back.
- **CLI.** Ten PascalCase verbs: `Scan`, `Project`, `Dialects`, `Atlas`,
  `Recurse`, `Resolve`, `Publish`, `Catalog`, `Generation` and `Summary`. A bare
  invocation runs `Summary`.
- **Build.** [`Exchange`][Exchange] 🔁 is a Rust Element with an
  [`Exchange`][Exchange] 🔁 library and binary target, built in the Land
  workspace. Land builds are single-Variant via
  `Maintain Build --Variant <name>`. [`Exchange`][Exchange] 🔁 carries no shell
  script; its build script is `Configuration/Build.rs`.

---

## Source Map 🗺️

| Path                                 | Role                                                                                                                                      |
| ------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------- |
| `Configuration/Source/Library.rs`    | Crate root: declares the modules and the `Version` constant (`CARGO_PKG_VERSION`).                                                        |
| `Configuration/Source/Main.rs`       | Binary entry: `Hosted::CLI_Main!(CLI)` parses and dispatches the PascalCase verb surface.                                                 |
| `Configuration/Source/Assembly.rs`   | [`Exchange`][Exchange] 🔁's own Composite assembly: five materials, requires `filesystem`, provides `exchange`.                           |
| `Configuration/Source/Scan.rs`       | Finds and parses every Element `Assembly.rs` (standard or `Runtime/` category path).                                                      |
| `Configuration/Source/Declare.rs`    | Parses one `Element_Assembly!` declaration with `syn`; reads `DIALECT`, `EXPORTS` and `NODES` constants.                                  |
| `Configuration/Source/Dialects.rs`   | Builds the assembly and custom dialect catalog and checks every export against it.                                                        |
| `Configuration/Source/Project.rs`    | Projects declarations and custom dialect operations into `Composite::Vocabulary::Export::Export::ExportExport` records.                   |
| `Configuration/Source/Resolve.rs`    | Matches `Requires` against `Provides`; reports misses.                                                                                    |
| `Configuration/Source/Publish.rs`    | Writes exports, dialects, proposals and readings to the Knowledge store families.                                                         |
| `Configuration/Source/Catalog.rs`    | Builds the typed catalog summary (`Catalog::Model::Summary`) in memory; no JSON artifact is emitted.                                      |
| `Configuration/Source/Generation.rs` | Derives the typed generation catalog from the [`Maintain`][Maintain] 💪🏻 registry, validates it against the scan and returns it in memory. |
| `Configuration/Source/Atlas.rs`      | Ingests the tree into the nested `Composite::Structure::Atlas::Atlas::AtlasAtlas` graph.                                                  |
| `Configuration/Source/Checks.rs`     | Generates compatibility, conformance and atlas checks from the current codebase.                                                          |
| `Configuration/Source/Recurse.rs`    | Reverse-projects a proposal and reads its placement, reuse and conflicts.                                                                 |
| `Configuration/Source/CLI/`          | `Root`, `Verb`, `Run` and `Version`; `Run/Inspect/*` read-only verbs and `Run/Artifact/*` artifact verbs.                                 |
| `Configuration/Build.rs`             | Build script: emits the package version and build identity through `Identity::Emit::Standard::Fn`.                                        |
| `Cargo.toml`                         | Package manifest, library/binary targets and seven test targets.                                                                          |
| `Test/`                              | Rust test gates: 64 files across seven targets.                                                                                           |
| `Proposal/`                          | Checked-in proposal examples (`Example`, `Family`, `StateMachine`, `Wiring`).                                                             |
| `Source/Template.rs`                 | Element index-card template scanned by [`Maintain`][Maintain] 💪🏻's `Grammar::Template!`.                                                  |
| `README.md`                          | Element overview.                                                                                                                         |

---

## Boundaries 🧱

- **No Element imports.** [`Exchange`][Exchange] 🔁 reads each Element's
  `Assembly.rs`, `Export.rs`/`Export.ts`, `AtlasNodes.rs`/`.ts` and `NODES`
  constants as source. It never imports or compiles another Element's crate.
- **[`Maintain`][Maintain] 💪🏻 owns the generation registry.** The pure data
  tables in the `Element/Maintain/GeneratorRegistry/Source/` hierarchy (the
  `Library.rs` barrel plus nameless `Owner`/`Ledger`/`Generator`/`Derivation`/
  `Artifact`/`Emission`/`Input`/`CLI` leaves; Land-root relative) are
  [`Maintain`][Maintain] 💪🏻's data, published as
  `Target/Knowledge.redb#DerivedGenerationRegistry` rows.
  [`Exchange`][Exchange] 🔁 validates and projects those rows and keeps no
  second generator list; findings, the splice allowlist and generator discovery
  stay with [`Maintain`][Maintain] 💪🏻.
- **[`Rest`][Rest] ⛱️ owns the compiled VS Code tree.** There is no Output
  Element. [`Exchange`][Exchange] 🔁 does not touch the compiled tree; it scans
  declarations and projects export records.
- **Store families.** [`Exchange`][Exchange] 🔁 publishes
  `Store::Interface::Export`, `Store::Interface::Dialect`,
  `Store::Interface::Proposal` and `Store::Interface::Reading`. The Store crate
  owns the schemas and the write validation.
- **Land contracts.** Land telemetry is OTLP-only and dev-opt-in, span
  timestamps are Unix-epoch nanoseconds. [`Exchange`][Exchange] 🔁 itself
  carries no telemetry code. The [`Vine`][Vine] 🌿 gRPC contract is
  loopback-only, token-authenticated and optionally TLS-wrapped;
  [`Exchange`][Exchange] 🔁 does not link [`Vine`][Vine] 🌿.
- **Builds.** Land selects a shell variant through
  `Maintain Build --Variant <name>` or a profile through
  `Maintain Build --Profile <name>`; each Element keeps its own build/smoke
  scripts (`prepublishOnly.sh`, and `Run.sh` where present), and
  [`Exchange`][Exchange] 🔁 carries none.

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
| `Catalog`    | Print the typed catalog summary.                                                                                                                            |
| `Generation` | Print the typed derived generation catalog.                                                                                                                 |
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

`Catalog` prints the typed catalog summary. `Generation` prints the typed
generation catalog after validating the [`Maintain`][Maintain] 💪🏻 registry
against the scan. No verb writes a JSON artifact. `Publish` defaults the store
to `<Root>/Target/Knowledge.redb`.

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

- [Architecture.md][Architecture] - layer map, scan-to-publish flow and the
  generation catalog.
- [DeepDive.md][DeepDive] - module contracts, data shapes and gates.
- [README.md][ElementREADME] - [`Exchange`][Exchange] 🔁 Element overview.
- [README.md][LandREADME] - Land overview and Element index.
- [`Maintain`][Maintain] 💪🏻 - generation registry owner.
- [`Rest`][Rest] ⛱️ - compiled VS Code tree owner.

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Exchange) |
[Report an Issue](https://github.com/CodeEditorLand/Exchange/issues)

---

## Reference Links 🔗

[Architecture]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/Architecture.md
[DeepDive]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/DeepDive.md
[ElementREADME]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/README.md
[LandREADME]: https://github.com/CodeEditorLand/Land
[Air]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/README.md
[Cache]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/README.md
[Cocoon]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/README.md
[Common]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/README.md
[Echo]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/README.md
[Exchange]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/README.md
[Grove]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/README.md
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]:
	https://github.com/CodeEditorLand/Maintain/blob/Current/Documentation/GitHub/README.md
[Mist]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/README.md
[Mountain]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/README.md
[Rest]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/README.md
[SideCar]:
	https://github.com/CodeEditorLand/SideCar/blob/Current/Documentation/GitHub/README.md
[Sky]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Documentation/GitHub/README.md
[Vine]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/README.md
[Water]: https://github.com/CodeEditorLand/Water
[Wind]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/README.md
[Worker]:
	https://github.com/CodeEditorLand/Worker/blob/Current/Documentation/GitHub/README.md
