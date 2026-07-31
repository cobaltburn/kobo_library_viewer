use crate::downloader::Downloader;
use tracing::Level;
use tracing_subscriber::{filter::Targets, layer::SubscriberExt, util::SubscriberInitExt};

mod downloader;
mod error;
mod message;
mod middleware;
mod parse;
mod request;
mod user;
mod view;

fn main() -> iced::Result {
    let filter = Targets::new()
        .with_default(Level::WARN)
        .with_target("kobo_library_viewer", Level::DEBUG);
    tracing_subscriber::registry()
        .with(filter)
        .with(tracing_subscriber::fmt::layer())
        .init();

    log::info!("logging enabled");

    iced::application(Downloader::default(), Downloader::update, Downloader::view).run()
}
