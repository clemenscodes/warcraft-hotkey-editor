use crate::custom_keys::KeysText;
use crate::custom_keys::command::KeysCommand;
use domain_driven_design_application::change::Change;
use domain_driven_design_application::port::DrivenPort;
use domain_driven_design_application::query::Query;

pub trait KeyChangeModel<CommandType: KeysCommand>: DrivenPort {
    fn change_text(
        &self,
        keys_text: &KeysText,
        command: CommandType,
    ) -> Change<KeysText, CommandType::Outcome>;
}

pub trait KeyQueryModel<QueryType: Query>: DrivenPort {
    fn answer_query(&self, keys_text: &KeysText, query: &QueryType) -> QueryType::Output;
}
