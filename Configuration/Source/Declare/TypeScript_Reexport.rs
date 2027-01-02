//! # LibraryExchange::Declare::TypeScript_Reexport: read a re-exported TS default
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Text>, <Name>) -> Result<Option<String>, String>`: reads the
//!   default string of an `export { default as <Name> } from "<Specifier>";`
//!   re-export by loading the sibling module (`.js` resolves to `.ts`) and its
//!   `const Value = "..."` (allowing the literal to sit on the following line)
//!   or `export default "..."` default.
//!
//! ## Limits
//!
//! - Textual scan, not a TypeScript parse; only a single named default
//!   re-export is resolved.

/// Read one re-exported default string from a decomposed TypeScript export.
pub(super) fn Fn(
	Path: &Path,

	Text: &str,

	Name: &str,
) -> Result<Option<String>, String> {
	let Read = |At: &Path, Source: &str| -> Result<Option<String>, String> {
		for Line in Source.lines() {
			let Trim = Line.trim();

			let Some(Rest) = Trim.strip_prefix("export default") else {
				continue;
			};

			let Some(After) = Rest.trim().strip_prefix('"') else {
				continue;
			};

			let Some((Raw, _)) = After.split_once('"') else {
				return Err(format!(
					"{} is not a closed string literal",
					At.display()
				));
			};

			return Ok(Some(Raw.to_string()));
		}

		let Lines: Vec<&str> = Source.lines().collect();

		for (Index, Line) in Lines.iter().enumerate() {
			let Trim = Line.trim();

			let Some(Rest) = Trim.strip_prefix("const Value") else {
				continue;
			};

			if !Rest
				.starts_with(|Each: char| Each.is_whitespace() || Each == '=')
			{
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
								At.display()
							));
						};

						return Ok(Some(Raw.to_string()));
					}
				}

				if Next >= Lines.len() {
					return Err(format!(
						"{} is not a string literal",
						At.display()
					));
				}

				Search.push('\n');

				Search.push_str(Lines[Next]);

				Next += 1;
			}
		}

		Ok(None)
	};

	let Prefix = format!("default as {Name}");

	for Line in Text.lines() {
		let Trim = Line.trim();

		if !Trim.starts_with("export {") || !Trim.contains(&Prefix) {
			continue;
		}

		let Some((_, After)) = Trim.split_once("from") else {
			continue;
		};

		let Some(Start) = After.find('"') else {
			continue;
		};

		let Tail = &After[Start + 1..];

		let Some((Specifier, _)) = Tail.split_once('"') else {
			return Err(format!(
				"{}: {Name} re-export is not a closed specifier",
				Path.display()
			));
		};

		let Dir = Path.parent().unwrap_or(Path::new("."));

		let Module = Dir.join(Specifier);

		let Module = match Module.extension().and_then(|Each| Each.to_str()) {
			Some("js") => Module.with_extension("ts"),

			Some("jsx") => Module.with_extension("tsx"),

			Some("mjs") => Module.with_extension("mts"),

			Some("cjs") => Module.with_extension("cts"),

			_ => Module,
		};

		if !Module.is_file() {
			return Err(format!(
				"{}: re-exported module `{}` is missing",
				Path.display(),
				Module.display()
			));
		}

		let Module_Text = Hosted::File::Reads::Read::Fn(&Module)?;

		return Read(&Module, &Module_Text);
	}

	Ok(None)
}

use std::path::Path;
