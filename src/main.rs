use crate::downloader::Downloader;
use tracing::Level;
use tracing_subscriber::{filter::Targets, layer::SubscriberExt, util::SubscriberInitExt};

mod action;
mod downloader;
mod error;
mod message;
mod middleware;
mod parse;
mod request;
mod screen;
mod settings;
mod user;
mod widget;

fn main() -> iced::Result {
    let filter = Targets::new()
        .with_default(Level::WARN)
        .with_target("kobo_library_viewer", Level::DEBUG)
        .with_target("iced_futures::subscription::tracker", Level::ERROR);
    tracing_subscriber::registry()
        .with(filter)
        .with(tracing_subscriber::fmt::layer())
        .init();

    log::info!("logging enabled");

    iced::application(Downloader::new, Downloader::update, Downloader::view).run()
}
