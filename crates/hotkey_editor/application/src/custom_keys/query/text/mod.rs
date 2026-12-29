use crate::custom_keys::KeysText;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TextQuery<QueryType> {
    pub keys_text: KeysText,
    pub query: QueryType,
}

impl<QueryType> Layer for TextQuery<QueryType> {
    type Layer = ApplicationLayer;
}

impl<QueryType: Query> Query for TextQuery<QueryType> {
    type Output = QueryType::Output;
}
