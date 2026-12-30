//! # LibraryExchange::Atlas::Store_Family_Nodes: Store family nodes
//!
//! ## Contract
//!
//! - `Fn() -> Vec<Node>`: the Store family semantic nodes, shared by the Atlas
//!   and Recurse.
//!
//! ## Limits
//!
//! - Reads `Store::Foundation::Family::All::Fn`; it does not scan files.

/// The Store family semantic nodes, shared by the Atlas and Recurse.
pub fn Fn() -> Vec<Node> {

	let mut Out:Vec<Node> = Vec::new();

	for Each in Store::Foundation::Family::All::Fn() {
		let ID = format!("Land/Substrate/Store/Catalog/Family/{}", Each.Name);

		let Fields = Each.Field.join(";");

		let Projection = Each.Projection.unwrap_or("");

		Out.push(Node::New(
			&ID,

			"Family",

			Some("Land/Substrate/Store/Catalog"),

			&[
				("check", Each.Check),

				("fields", &Fields),

				("projection", Projection),

				("schema", Each.Schema),

				("subject", Each.Subject),

				("title", Each.Title),

				("visibility", Each.Visibility),
			],
		));
	}

	Out
}

use Composite::Structure::Atlas::Node::Struct as Node;
