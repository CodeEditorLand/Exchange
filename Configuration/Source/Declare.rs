//! # LibraryExchange::Declare: parse one Element's `Element_Assembly!` source
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<Declaration, String>`: reads one `Assembly.rs`,
//!   finds the `Element_Assembly!` macro invocation and returns its `Name`,
//!   `Materials`, `Requires` and `Provides` with the source path.
//! - `Dialect(<Path>) -> Result<Dialect, String>`: reads one `Export.rs` or
//!   `Export.ts` `DIALECT` constant.
//! - `Exports(<Path>) -> Result<Vec<Payload>, String>`: reads the optional
//!   `EXPORTS` constant and parses one payload per
//!   `operation|inputs|outputs|requires|provides` record; an absent constant is
//!   an empty list.
//! - `MUST` refuse a file with no `Element_Assembly!` invocation, an unknown
//!   key, or a material tuple that does not have five fields.
//! - `MUST` refuse a malformed `EXPORTS` record, a duplicate operation or a
//!   duplicate list entry.
//! - `MUST NOT` compile or import the Element's crate; the declaration is read
//!   as source.
//!
//! ## Limits
//!
//! - Reads only the first `Element_Assembly!` invocation in one file.
//! - Reads only the first `DIALECT` and `EXPORTS` constants in one file.
//! - Does not resolve Division identifiers through `Composite::Catalogue`.
//! - `Material` and `Payload` are the owner rows reused by `Catalog::Json`;
//!   they derive `Serialize` with camelCase keys.

use std::{collections::BTreeSet, path::Path};

use serde::Serialize;
use syn::{
	Ident,
	LitStr,
	Token,
	bracketed,
	parenthesized,
	parse::{Parse, ParseStream},
	spanned::Spanned,
};

/// One material tuple of an Element assembly.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Material {
	/// Material name.
	pub Name:String,

	/// Composite Division name.
	pub Division:String,

	/// Composite Operation name.
	pub Operation:String,

	/// Accepted input kind.
	pub Input:String,

	/// Emitted output kind.
	pub Output:String,
}

/// One Element assembly declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declaration {
	/// Element name.
	pub Element:String,

	/// Materials the Element implements.
	pub Materials:Vec<Material>,

	/// Provider keys the Element requires.
	pub Requires:Vec<String>,

	/// Provider keys the Element provides.
	pub Provides:Vec<String>,

	/// The declaration site.
	pub Source:String,
}

/// One operation's payload contract declared by an `EXPORTS` constant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Payload {
	/// Dialect operation this payload belongs to.
	pub Operation:String,

	/// Accepted input kinds.
	pub Inputs:Vec<String>,

	/// Emitted output kinds.
	pub Outputs:Vec<String>,

	/// Capabilities required from other owners.
	pub Requires:Vec<String>,

	/// Capabilities provided to other owners.
	pub Provides:Vec<String>,
}

/// Parse one `Assembly.rs` file.
pub fn Fn(Path:&Path) -> Result<Declaration, String> {
	let File = Hosted::Code::Parse::Fn(Path).map_err(|Each| Each.join("; "))?;

	for Item in File.items {
		let syn::Item::Macro(Each) = Item else {
			continue;
		};

		let Last =
			Each.mac.path.segments.last().map(|Each| Each.ident.to_string());

		if Last.as_deref() != Some("Element_Assembly") {
			continue;
		}

		let Raw = syn::parse2::<Raw>(Each.mac.tokens.clone())
			.map_err(|Error| format!("{}: {Error}", Path.display()))?;

		return Ok(Declaration {
			Element:Raw.Name,

			Materials:Raw.Materials,

			Requires:Raw.Requires,

			Provides:Raw.Provides,

			Source:Path.display().to_string(),
		});
	}

	Err(format!("{}: no Element_Assembly! declaration", Path.display()))
}

/// Parse one dialect declaration by file extension.
pub fn Dialect(Path:&Path) -> Result<Composite::Dialect::Dialect, String> {
	match Path.extension().and_then(|Each| Each.to_str()) {
		Some("rs") => Rust_Dialect(Path),

		Some("ts" | "tsx" | "js") => TypeScript_Dialect(Path),

		Other => {
			Err(format!(
				"{}: no dialect parser for `{}`",
				Path.display(),
				Other.unwrap_or("")
			))
		},
	}
}

/// Parse one dialect's optional `EXPORTS` payload constant by file extension.
pub fn Exports(Path:&Path) -> Result<Vec<Payload>, String> {
	match Path.extension().and_then(|Each| Each.to_str()) {
		Some("rs") => Rust_Exports(Path),

		Some("ts" | "tsx" | "js") => TypeScript_Exports(Path),

		Other => {
			Err(format!(
				"{}: no payload parser for `{}`",
				Path.display(),
				Other.unwrap_or("")
			))
		},
	}
}

/// Read the optional `NODES` constant of an `AtlasNodes.rs`/`.ts` file.
pub fn Nodes(Path:&Path) -> Result<Option<String>, String> {
	match Path.extension().and_then(|Each| Each.to_str()) {
		Some("rs") => {
			let Text = Hosted::File::Read::Fn(Path)?;

			Ok(Hosted::Code::Const::Fn(&Text, "NODES"))
		},

		Some("ts" | "tsx" | "js") => {
			let Text = Hosted::File::Read::Fn(Path)?;

			TypeScript_String(&Text, "NODES")
		},

		Other => {
			Err(format!(
				"{}: no Atlas node parser for `{}`",
				Path.display(),
				Other.unwrap_or("")
			))
		},
	}
}

/// Parse one Rust `Export.rs` file's `DIALECT` constant.
fn Rust_Dialect(Path:&Path) -> Result<Composite::Dialect::Dialect, String> {
	let File = Hosted::Code::Parse::Fn(Path).map_err(|Each| Each.join("; "))?;

	for Item in File.items {
		let syn::Item::Const(Each) = Item else {
			continue;
		};

		if Each.ident != "DIALECT" {
			continue;
		}

		let syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(Text), .. }) =
			*Each.expr
		else {
			return Err(format!(
				"{}: DIALECT is not a string literal",
				Path.display()
			));
		};

		return Composite::Dialect::Dialect::Parse(&Text.value()).ok_or_else(
			|| format!("{}: DIALECT is not a valid dialect", Path.display()),
		);
	}

	Err(format!("{}: no DIALECT constant", Path.display()))
}

/// Parse one TypeScript `Export.ts` file's `DIALECT` constant.
fn TypeScript_Dialect(
	Path:&Path,
) -> Result<Composite::Dialect::Dialect, String> {
	let Text = Hosted::File::Read::Fn(Path)?;

	let Some(Raw) = TypeScript_String(&Text, "DIALECT")? else {
		return Err(format!("{}: no DIALECT constant", Path.display()));
	};

	Composite::Dialect::Dialect::Parse(&Raw).ok_or_else(|| {
		format!("{}: DIALECT is not a valid dialect", Path.display())
	})
}

/// Parse one Rust `Export.rs` file's optional `EXPORTS` constant.
fn Rust_Exports(Path:&Path) -> Result<Vec<Payload>, String> {
	let File = Hosted::Code::Parse::Fn(Path).map_err(|Each| Each.join("; "))?;

	for Item in File.items {
		let syn::Item::Const(Each) = Item else {
			continue;
		};

		if Each.ident != "EXPORTS" {
			continue;
		}

		let syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(Text), .. }) =
			*Each.expr
		else {
			return Err(format!(
				"{}: EXPORTS is not a string literal",
				Path.display()
			));
		};

		return Payloads(&Text.value())
			.map_err(|Error| format!("{}: {Error}", Path.display()));
	}

	Ok(Vec::new())
}

/// Parse one TypeScript `Export.ts` file's optional `EXPORTS` constant.
fn TypeScript_Exports(Path:&Path) -> Result<Vec<Payload>, String> {
	let Text = Hosted::File::Read::Fn(Path)?;

	let Some(Raw) = TypeScript_String(&Text, "EXPORTS")? else {
		return Ok(Vec::new());
	};

	Payloads(&Raw).map_err(|Error| format!("{}: {Error}", Path.display()))
}

/// Read the first quoted string after `export const <Name> =`, allowing the
/// value to sit on the following line.
fn TypeScript_String(Text:&str, Name:&str) -> Result<Option<String>, String> {
	let Prefix = format!("export const {Name}");

	let Lines:Vec<&str> = Text.lines().collect();

	for (Index, Line) in Lines.iter().enumerate() {
		let Trim = Line.trim();

		let Some(Rest) = Trim.strip_prefix(&Prefix) else {
			continue;
		};

		if !Rest.starts_with(|Each:char| Each.is_whitespace() || Each == '=') {
			continue;
		}

		let mut Search = Rest.to_string();

		let mut Next = Index + 1;

		loop {
			if let Some((_, After)) = Search.split_once('=') {
				if let Some(Start) = After.find('"') {
					let Tail = &After[Start + 1..];

					let Some((Raw, _)) = Tail.split_once('"') else {
						return Err(format!(
							"{} is not a closed string literal",
							Name
						));
					};

					return Ok(Some(Raw.to_string()));
				}
			}

			if Next >= Lines.len() {
				return Err(format!("{} is not a string literal", Name));
			}

			Search.push('\n');

			Search.push_str(Lines[Next]);

			Next += 1;
		}
	}

	Ok(None)
}

/// Parse the compact `EXPORTS` grammar.
///
/// Records are separated by `;`; each record has five `|` fields:
/// `operation|inputs|outputs|requires|provides`. Lists are comma-separated.
fn Payloads(Text:&str) -> Result<Vec<Payload>, String> {
	let Text = Text.trim();

	if Text.is_empty() {
		return Ok(Vec::new());
	}

	let mut Out:Vec<Payload> = Vec::new();

	let mut Seen:BTreeSet<String> = BTreeSet::new();

	for Record in Text.split(';') {
		let Record = Record.trim();

		if Record.is_empty() {
			return Err(String::from("EXPORTS has an empty record"));
		}

		let Fields:Vec<&str> = Record.split('|').collect();

		if Fields.len() != 5 {
			return Err(format!(
				"EXPORTS record `{Record}` must have five fields `operation|inputs|outputs|requires|provides`"
			));
		}

		let Operation = Fields[0].trim();

		if Operation.is_empty() {
			return Err(String::from("EXPORTS has an empty operation"));
		}

		if Operation.chars().any(char::is_whitespace) || Operation.contains(',')
		{
			return Err(format!(
				"EXPORTS operation `{Operation}` contains whitespace or a comma"
			));
		}

		if !Seen.insert(Operation.to_string()) {
			return Err(format!("EXPORTS repeats operation `{Operation}`"));
		}

		Out.push(Payload {
			Operation:Operation.to_string(),

			Inputs:Payload_List(Fields[1], "input", Operation)?,

			Outputs:Payload_List(Fields[2], "output", Operation)?,

			Requires:Payload_List(Fields[3], "requirement", Operation)?,

			Provides:Payload_List(Fields[4], "provider", Operation)?,
		});
	}

	Ok(Out)
}

/// Parse one comma-separated payload list field.
fn Payload_List(
	Field:&str,

	Label:&str,

	Operation:&str,
) -> Result<Vec<String>, String> {
	let Field = Field.trim();

	if Field.is_empty() {
		return Ok(Vec::new());
	}

	let mut Out:Vec<String> = Vec::new();

	let mut Seen:BTreeSet<String> = BTreeSet::new();

	for Token in Field.split(',') {
		let Token = Token.trim();

		if Token.is_empty() {
			return Err(format!(
				"EXPORTS operation `{Operation}` has an empty {Label}"
			));
		}

		if Token.chars().any(char::is_whitespace) {
			return Err(format!(
				"EXPORTS operation `{Operation}` {Label} `{Token}` contains whitespace"
			));
		}

		if !Seen.insert(Token.to_string()) {
			return Err(format!(
				"EXPORTS operation `{Operation}` repeats {Label} `{Token}`"
			));
		}

		Out.push(Token.to_string());
	}

	Ok(Out)
}

/// The macro body before validation.
struct Raw {
	Name:String,

	Materials:Vec<Material>,

	Requires:Vec<String>,

	Provides:Vec<String>,
}

impl Parse for Raw {
	fn parse(Input:ParseStream) -> syn::Result<Self> {
		let mut Name:Option<String> = None;

		let mut Materials:Option<Vec<Material>> = None;

		let mut Requires:Option<Vec<String>> = None;

		let mut Provides:Option<Vec<String>> = None;

		while !Input.is_empty() {
			let Key:Ident = Input.parse()?;

			Input.parse::<Token![:]>()?;

			match Key.to_string().as_str() {
				"Name" => {
					let Value:LitStr = Input.parse()?;

					Name = Some(Value.value());
				},

				"Materials" => {
					let Content;

					bracketed!(Content in Input);

					let Items =
						Content.parse_terminated(Material_Parse, Token![,])?;

					Materials = Some(Items.into_iter().collect());
				},

				"Requires" => {
					Requires = Some(Strings(Input)?);
				},

				"Provides" => {
					Provides = Some(Strings(Input)?);
				},

				Other => {
					return Err(syn::Error::new(
						Key.span(),
						format!("unknown Element_Assembly key `{Other}`"),
					));
				},
			}

			if Input.peek(Token![,]) {
				Input.parse::<Token![,]>()?;
			}
		}

		Ok(Self {
			Name:Name.ok_or_else(|| {
				syn::Error::new(Input.span(), "missing `Name`")
			})?,

			Materials:Materials.ok_or_else(|| {
				syn::Error::new(Input.span(), "missing `Materials`")
			})?,

			Requires:Requires.ok_or_else(|| {
				syn::Error::new(Input.span(), "missing `Requires`")
			})?,

			Provides:Provides.ok_or_else(|| {
				syn::Error::new(Input.span(), "missing `Provides`")
			})?,
		})
	}
}

/// Parse one bracketed string list.
fn Strings(Input:ParseStream) -> syn::Result<Vec<String>> {
	let Content;

	bracketed!(Content in Input);

	let Items = Content.parse_terminated(
		|Input:ParseStream| Input.parse::<LitStr>(),
		Token![,],
	)?;

	Ok(Items.into_iter().map(|Each| Each.value()).collect())
}

/// Parse one material tuple.
fn Material_Parse(Input:ParseStream) -> syn::Result<Material> {
	let Content;

	parenthesized!(Content in Input);

	let Name:LitStr = Content.parse()?;

	Content.parse::<Token![,]>()?;

	let Division:Ident = Content.parse()?;

	Content.parse::<Token![,]>()?;

	let Operation:LitStr = Content.parse()?;

	Content.parse::<Token![,]>()?;

	let Input:LitStr = Content.parse()?;

	Content.parse::<Token![,]>()?;

	let Output:LitStr = Content.parse()?;

	Ok(Material {
		Name:Name.value(),

		Division:Division.to_string(),

		Operation:Operation.value(),

		Input:Input.value(),

		Output:Output.value(),
	})
}
