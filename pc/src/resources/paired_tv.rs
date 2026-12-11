// scaffolded by striga — safe to edit

use striga_contract::Id;
/// The PairedTv resource.
#[striga::resource(table = "paired_tvs")]
pub struct PairedTv {
    /// The resource identifier.
    #[striga(id)]
    pub id: Id<Self>,
    pub name: String,
    pub address: String,
    pub token: String,
}
