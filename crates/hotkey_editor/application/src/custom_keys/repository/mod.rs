use crate::custom_keys::KeysText;
use domain_driven_design_application::port::DrivenPort;

pub trait KeysRepository: DrivenPort {
    type RepositoryError;

    fn try_read_text(&self) -> Result<KeysText, Self::RepositoryError>;

    fn try_save_text(&self, keys_text: KeysText) -> Result<(), Self::RepositoryError>;
}
