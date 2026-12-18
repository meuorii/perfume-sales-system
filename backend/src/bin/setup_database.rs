#[tokio::main]
async fn main() {
    if let Err(message) = hsi_backend::setup::run().await {
        eprintln!("Setup stopped: {message}");
        eprintln!(
            "No automatic retries or credential rotation were performed after this error. Rerun to resume."
        );
        std::process::exit(1);
    }
}
