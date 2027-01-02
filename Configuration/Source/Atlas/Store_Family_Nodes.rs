//! # LibraryExchange::Atlas::Store_Family_Nodes: Store family nodes
//!
//! ## Contract
//!
//! - `Fn() -> Vec<Node>`: the Store family semantic nodes, shared by the Atlas
//!   and Recurse.
//!
//! ## Limits
//!
//! - Reads `Store::Foundation::Contracts::Family::All::Fn`; it does not scan files.

/// The Store family semantic nodes, shared by the Atlas and Recurse.
pub fn Fn() -> Vec<Node::Struct> {
	let mut Out: Vec<Node::Struct> = Vec::new();

	for Each in Store::Foundation::Contracts::Family::All::Fn() {
		let Name = Each.Name();

		let ID = format!("Land/Substrate/Store/Catalog/Family/{Name}");

		let Fields = Each.Field().join(";");

		let Projection = Each.Projection().unwrap_or_default();

		let Check = Each.Check();

		let Schema = Each.Schema();

		let Subject = Each.Subject();

		let Title = Each.Title();

		let Visibility = Each.Visibility();

		Out.push(Node::New::Fn(
			&ID,
			"Family",
			Some("Land/Substrate/Store/Catalog"),
			&[
				("check", &Check),
				("fields", &Fields),
				("projection", &Projection),
				("schema", &Schema),
				("subject", &Subject),
				("title", &Title),
				("visibility", &Visibility),
			],
		));
	}

	Out
}

use Composite::Structure::Atlas::Node;
