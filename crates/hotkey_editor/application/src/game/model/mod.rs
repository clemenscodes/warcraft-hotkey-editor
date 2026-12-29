use domain_driven_design_application::port::DrivenPort;
use domain_driven_design_application::query::Query;

pub trait GameModel<QueryType: Query>: DrivenPort {
    fn answer_query(&self, query: &QueryType) -> QueryType::Output;
}
