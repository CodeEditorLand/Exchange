//! # LibraryExchange::Generation::Support::Output_Ok: validate one output
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Output>) -> Result<(), String>`: whether `Output` is a
//!   Land-root-relative generated output under a known Element tree, `Target/`
//!   or `Documentation/`, with an optional `#Section` suffix.
//!
//! ## Limits
//!
//! - Existence is not required; several outputs are build-time artifacts under
//!   `Target/`.

/// Whether `Output` is a Land-root-relative generated output under a known
/// Element tree, `Target/` or `Documentation/`, with an optional `#Section`
/// suffix.
pub(in crate::Generation) fn Fn(Root:&Path, Output:&str) -> Result<(), String> {

	let (Path, Section) = match Output.split_once('#') {
		Some((Path, Section)) => (Path, Some(Section)),

		None => (Output, None),
	};

	if let Some(Section) = Section {
		if Section.is_empty() || Section.contains('/') || Section.contains('#')

		{
			return Err(format!("`{Output}` has a malformed section"));
		}
	}

	if Path.is_empty() || Path.starts_with('/') || Path.contains('\\') {
		return Err(format!(
			"`{Output}` is not a Land-root-relative output path"
		));
	}

	let Segments:Vec<&str> = Path.split('/').collect();

	if Segments
		.iter()
		.any(|Each| Each.is_empty() || *Each == "." || *Each == "..")

	{
		return Err(format!("`{Output}` has an empty or parent segment"));
	}

	if Segments[0] == "Target" {
		return match Segments.len() >= 2 {
			true => Ok(()),

			false => Err(format!("`{Output}` is not a `Target/` output path")),
		};
	}

	if Segments[0] == "Documentation" {
		return match Segments.len() >= 2 {
			true => Ok(()),

			false => {
				Err(format!("`{Output}` is not a `Documentation/` output path"))
			},
		};
	}

	if Segments[0] == "Element" && Segments.len() >= 3 {
		return match Root.join("Element").join(Segments[1]).is_dir() {
			true => Ok(()),

			false => {
				Err(format!(
					"`{Output}` names unknown Element `{}`",

					Segments[1]
				))
			},
		};
	}

	Err(format!("`{Output}` is not under `Element/<Element>/` or `Target/`"))
}

use std::path::Path;
