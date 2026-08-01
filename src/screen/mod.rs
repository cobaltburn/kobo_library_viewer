use crate::action::kobo;
use crate::{downloader::Downloader, message::Message};
use iced::Alignment;
use iced::widget::scrollable;
use iced::{
    Element, Length,
    widget::{self, button, column, container, row, text},
};
use iced_aw::Wrap;

impl Downloader {
    pub fn view(&self) -> Element<'_, Message> {
        let qr_code = self.activation.as_ref().map(|(handle, code)| {
            container(column![
                widget::image(handle),
                text!("Activation Code: {}", code)
            ])
            .center(Length::Fill)
        });

        let covers = self
            .books
            .iter()
            .flat_map(|e| e.cover_image.as_ref().map(|handle| widget::image(handle)))
            .map(Into::into)
            .collect();
        let covers = Wrap::with_elements(covers)
            .spacing(10)
            .line_spacing(10)
            .align_items(Alignment::Center);

        column![
            row![
                button("Login").on_press(kobo::Action::Activate.into()),
                button("Book list").on_press(kobo::Action::GetBookList.into()),
            ],
            qr_code,
            scrollable(container(covers).center(Length::Fill)).width(Length::Fill)
        ]
        .spacing(10)
        .into()
    }
}
