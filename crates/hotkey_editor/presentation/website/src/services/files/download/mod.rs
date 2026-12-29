#[cfg(target_arch = "wasm32")]
pub(crate) fn start_transfer(filename: &str, contents: &str) {
    use browser_application::download::{DownloadRequest, DownloadService};
    use browser_infrastructure_downloader_blob::Downloader;
    use domain_driven_design_application::command::SynchronousCommandHandler;
    let filename = String::from(filename);
    let contents = String::from(contents);
    let request = DownloadRequest::from((filename, contents));
    let download = Downloader::try_from(())
        .map(DownloadService::from)
        .and_then(|service| service.dispatch_command(request));
    if let Err(error) = download {
        dioxus::logger::tracing::error!("download: {error}");
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn start_transfer(_filename: &str, _contents: &str) {}
