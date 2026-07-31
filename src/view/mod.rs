use crate::{downloader::Downloader, message::Message};
use iced::{
    Element, Length,
    widget::{self, button, column, container, row, text},
};

impl Downloader {
    pub fn view(&self) -> Element<'_, Message> {
        let qr_code = self.qr_code.as_ref().map(|handle| widget::image(handle));
        let activation_code = self
            .activation_code
            .as_ref()
            .map(|code| text!("Activation Code: {}", code));

        column![
            row![
                button("Activate").on_press(Message::Activate),
                button("Book list").on_press(Message::GetBookList)
            ],
            container(column![qr_code, activation_code]).center(Length::Fill),
        ]
        .into()
    }
}
