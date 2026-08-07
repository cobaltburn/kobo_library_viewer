use crate::{action::kobo, downloader::Downloader, message::Message, screen::Screen};
use iced::{
    Alignment, Element, Length,
    widget::{self, button, center, column, pick_list, row, scrollable, space, text},
};
use iced_aw::Wrap;

impl Downloader {
    pub fn view(&self) -> Element<'_, Message> {
        let screen: Element<_> = match &self.screen {
            Screen::Login(handle, code) => center(column![
                widget::image(handle),
                text!("Activation Code: {}", code)
            ])
            .padding(10)
            .into(),
            Screen::Library => {
                let covers = Wrap::with_elements(self.books().map(|e| e.icon(250, 40)).collect())
                    .spacing(10)
                    .line_spacing(10)
                    .align_items(Alignment::Center);
                scrollable(center(covers).padding(10))
                    .width(Length::Fill)
                    .into()
            }
        };
        let series: Vec<_> = self.books.keys().collect();

        column![
            row![
                button("Login").on_press(kobo::Action::Activate.into()),
                space::horizontal(),
                pick_list(series, self.current_series.as_ref(), |e| {
                    Message::SeriesSelect(e.clone())
                }),
                button(text("\u{1F5D8}").center()).on_press(kobo::Action::GetBookList.into()),
            ]
            .padding(10),
            screen
        ]
        .spacing(10)
        .into()
    }
}
