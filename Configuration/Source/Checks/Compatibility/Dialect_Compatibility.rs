//! # LibraryExchange::Checks::Compatibility::Dialect_Compatibility: four checks
//!
//! ## Contract
//!
//! - `Fn(Dialects) -> Vec<Compatibility_Check::Struct>`: four checks per
//!   dialect - self, minor bump, patch bump and major bump - with
//!   `Expected::Fn` computed from the documented version rule.
//!
//! ## Limits
//!
//! - Skips a dialect whose version fails to parse.

use Composite::Vocabulary::Dialect::Dialect::Struct as Dialect;
use Composite::Vocabulary::Version::Version::Struct as Version;

use super::Compatibility_Check::Struct as Compatibility_Check;

use super::Expected;

/// Generate four compatibility checks per dialect.
pub fn Fn(Dialects:&[Dialect]) -> Vec<Compatibility_Check> {
	let mut Out:Vec<Compatibility_Check> = Vec::new();

	for Each in Dialects {
		let Some(Consumer) = Version::Parse(&Each.Version) else {
			continue;
		};

		let Minor = Version::New(
			Consumer.Major,
			Consumer.Minor.saturating_add(1),
			None,
		);

		let Patch = Version::New(
			Consumer.Major,
			Consumer.Minor,
			Some(Consumer.Patch.unwrap_or(0).saturating_add(1)),
		);

		let Major = Version::New(Consumer.Major.saturating_add(1), 0, None);

		for Provider in [Consumer.clone(), Minor, Patch, Major] {
			Out.push(Compatibility_Check {
				Dialect:Each.Name.clone(),

				Expected:Expected::Fn(&Consumer, &Provider),

				Consumer:Consumer.clone(),

				Provider,
			});
		}
	}

	Out
}
