//! # LibraryExchange::Generation::Rows: the published generation-registry rows read as data
//!
//! ## Contract
//!
//! - `Decode(<Rows>) -> Document`: rebuilds the registry shape (`Schema`,
//!   `Owners`, `Generators`, `Overlaps`) from typed
//!   `Store::Derived::Kind::DerivedKindEnum::GenerationRegistry` rows (header,
//!   owner, generator and overlap rows; other row kinds are ignored).
//!
//! ## Limits
//!
//! - A decode shape only; `Generation::From_Rows` validates every row.

/// The published generation registry read as data.
pub(super) struct Document {
	/// Ledger schema (`Land.Generation/1`).
	pub(super) Schema: String,

	/// The owner rows.
	pub(super) Owners: Vec<Owner>,

	/// The generator rows.
	pub(super) Generators: Vec<Generator>,

	/// Output paths whose duplicate producer is allowlisted.
	pub(super) Overlaps: Vec<String>,
}

/// One owner row of the published generation registry.
pub(super) struct Owner {
	/// Owner name.
	pub(super) Name: String,

	/// Owner root relative to the Land root.
	pub(super) Root: String,

	/// Capabilities the owner provides.
	pub(super) Provides: Vec<String>,
}

/// One generator row of the published generation registry.
pub(super) struct Generator {
	/// Stable generator id.
	pub(super) ID: String,

	/// Owning owner name.
	pub(super) Owner: String,

	/// Provenance producer.
	pub(super) Producer: String,

	/// Generator source relative to the Land root.
	pub(super) Source: String,

	/// Migration status.
	pub(super) Status: String,

	/// Generated outputs.
	pub(super) Outputs: Vec<String>,
}

/// Decode the registry rows into the typed document shape.
pub(super) fn Decode(Rows: &[Store::Derived::Row::DerivedRowType]) -> Document {
	let mut Out = Document {
		Schema: String::new(),

		Owners: Vec::new(),

		Generators: Vec::new(),

		Overlaps: Vec::new(),
	};

	for Row in Rows {
		match Column_Text(Row, "Kind").as_str() {
			"Header" => Out.Schema = Column_Text(Row, "Schema"),

			"Owner" => {
				Out.Owners.push(Owner {
					Name: Column_Text(Row, "Name"),

					Root: Column_Text(Row, "Root"),

					Provides: Column_List(Row, "Provides"),
				})
			},

			"Generator" => {
				Out.Generators.push(Generator {
					ID: Column_Text(Row, "ID"),

					Owner: Column_Text(Row, "Owner"),

					Producer: Column_Text(Row, "Producer"),

					Source: Column_Text(Row, "Source"),

					Status: Column_Text(Row, "Status"),

					Outputs: Column_List(Row, "Outputs"),
				})
			},

			"Overlap" => Out.Overlaps.push(Column_Text(Row, "Path")),

			_ => {},
		}
	}

	Out
}

fn Column_Text(
	Row: &Store::Derived::Row::DerivedRowType,

	Name: &str,
) -> String {
	Row.Values
		.iter()
		.find(|Each| Each.Name == Name)
		.and_then(|Each| {
			match &Each.Value {
				Store::Derived::Value::DerivedValueEnum::Text(Text) => {
					Some(Text.clone())
				},

				_ => None,
			}
		})
		.unwrap_or_default()
}

fn Column_List(
	Row: &Store::Derived::Row::DerivedRowType,

	Name: &str,
) -> Vec<String> {
	Row.Values
		.iter()
		.find(|Each| Each.Name == Name)
		.and_then(|Each| {
			match &Each.Value {
				Store::Derived::Value::DerivedValueEnum::TextList(Items) => {
					Some(Items.clone())
				},

				_ => None,
			}
		})
		.unwrap_or_default()
}
