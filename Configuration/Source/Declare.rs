//! # LibraryExchange::Declare: parse one Element's `Element_Assembly!` source
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<Declaration, String>`: reads one `Assembly.rs`,
//!   finds the `Element_Assembly!` macro invocation and returns its `Name`,
//!   `Materials`, `Requires` and `Provides` with the source path.
//! - `MUST` refuse a file with no `Element_Assembly!` invocation, an unknown
//!   key, or a material tuple that does not have five fields.
//! - `MUST NOT` compile or import the Element's crate; the declaration is read
//!   as source.
//!
//! ## Limits
//!
//! - Reads only the first `Element_Assembly!` invocation in one file.
//! - Does not resolve Division identifiers through `Composite::Catalogue`.

use std::path::Path;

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
#[derive(Debug, Clone, PartialEq, Eq)]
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
