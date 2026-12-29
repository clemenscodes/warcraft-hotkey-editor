pub(crate) const UPLOAD_INPUT_ELEMENT_IDENTITY: &str = "upload-customkeys-input";

#[cfg(target_arch = "wasm32")]
pub(crate) fn start_transfer() {
    use browser_application::file_picker::request::FilePickerRequest;
    use browser_application::file_picker::service::FilePickerService;
    use browser_infrastructure_file_picker_input_element::FilePicker;
    use domain_driven_design_application::command::SynchronousCommandHandler;
    let element_identifier = String::from(UPLOAD_INPUT_ELEMENT_IDENTITY);
    let request = FilePickerRequest::from(element_identifier);
    let picker = FilePicker::try_from(())
        .map(FilePickerService::from)
        .and_then(|service| service.dispatch_command(request));
    if let Err(error) = picker {
        dioxus::logger::tracing::error!("file picker: {error}");
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn start_transfer() {}
