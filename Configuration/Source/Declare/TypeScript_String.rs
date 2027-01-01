//! # LibraryExchange::Declare::TypeScript_String: read a TS string constant
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Name>) -> Result<Option<String>, String>`: reads the first
//!   quoted string after `export const <Name> =`, allowing the value to sit on
//!   the following line.
//!
//! ## Limits
//!
//! - Textual scan, not a TypeScript parse; refuses an unclosed or non-string
//!   value.

/// Read the first quoted string after `export const <Name> =`, allowing the
/// value to sit on the following line.
pub(super) fn Fn(Text: &str, Name: &str) -> Result<Option<String>, String> {
	let Prefix = format!("export const {Name}");

	let Lines: Vec<&str> = Text.lines().collect();

	for (Index, Line) in Lines.iter().enumerate() {
		let Trim = Line.trim();

		let Some(Rest) = Trim.strip_prefix(&Prefix) else {
			continue;
		};

		if !Rest.starts_with(|Each: char| Each.is_whitespace() || Each == '=') {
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
