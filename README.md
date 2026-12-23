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
`Composite::Export` records, resolves `Requires` against `Provides` and writes
the records into the shared `Export` family of the Knowledge store.

The first projection covers the twelve Element assemblies currently in the tree:

- one `Capability` record per `Provides` key (`Element/Key`);
- one `Material` record per material (`Element/Name`), with the
  `Division/Operation` address and its input/output pair;
- the report names every unresolved requirement (`clock`, `filesystem`, `socket`
  today) instead of hiding it.

## Key Components

| Component     | Path                               | Description                                                          |
| ------------- | ---------------------------------- | -------------------------------------------------------------------- |
| Library Entry | `Configuration/Source/Library.rs`  | Declares the modules and the version constant.                       |
| Binary Entry  | `Configuration/Source/Main.rs`     | Parses the CLI and dispatches through `CLI::Run::Fn`.                |
| Assembly      | `Configuration/Source/Assembly.rs` | Exchange's own Composite assembly.                                   |
| CLI           | `Configuration/Source/CLI/`        | `Scan`, `Project`, `Resolve`, `Publish` and `Summary` verbs.         |
| Declare       | `Configuration/Source/Declare.rs`  | Parses one `Element_Assembly!` declaration with `syn`.               |
| Scan          | `Configuration/Source/Scan.rs`     | Finds and parses every `Element/*/Configuration/Source/Assembly.rs`. |
| Project       | `Configuration/Source/Project.rs`  | Projects declarations into `Composite::Export` records.              |
| Resolve       | `Configuration/Source/Resolve.rs`  | Matches `Requires` against `Provides`; reports misses.               |
| Publish       | `Configuration/Source/Publish.rs`  | Writes records to `Store::Export`.                                   |

## Usage

```bash
Exchange Scan --Root <Land>
Exchange Project --Root <Land>
Exchange Resolve --Root <Land>
Exchange Publish --Root <Land> --Store <Knowledge.redb>
Exchange Summary --Root <Land>
```

A bare `Exchange` invocation runs `Summary`. `Publish` defaults the store to
`<Root>/Target/Knowledge.redb`.

## Limits

- Reads the standard `Configuration/Source/Assembly.rs` path only.
- Water has no `Assembly.rs`; TypeScript Elements have no Rust assembly. They
  are not projected yet.
- The first pass treats provided keys as global capabilities; versioned
  compatibility and host-level providers are later policy.
- The CLI prints human-readable lines; there is no JSON output yet.

## Testing

```bash
cargo test -p Exchange
```
