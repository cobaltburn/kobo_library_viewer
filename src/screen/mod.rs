pub mod downloader;

use iced::widget::image;

#[derive(Debug, Clone)]
pub enum Screen {
    Login(image::Handle, String),
    Library,
}
