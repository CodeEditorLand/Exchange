//! # LibraryExchange::Generation::Support::Output_Ok: validate one output
//!
//! ## Contract
//!
//! - `Fn(<Output>) -> Result<(), String>`: whether `Output` is a structurally
//!   valid Land-root-relative generated output path with an optional `#Section`
//!   suffix.
//!
//! ## Limits
//!
//! - Output roots are not allowlisted here: the Maintain registry rows are the
//!   single owner of which outputs exist, so any Land-root-relative path the
//!   registry declares is accepted. Existence is not required; several outputs
//!   are build-time artifacts under `Target/`.

/// Whether `Output` is a structurally valid Land-root-relative generated output
/// path with an optional `#Section` suffix.
pub(in crate::Generation) fn Fn(Output:&str) -> Result<(), String> {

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

	Ok(())
}
