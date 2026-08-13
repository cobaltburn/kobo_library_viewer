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
                let books = self
                    .visible_books()
                    .map(|book| book.icon(250, 40))
                    .collect();

                let covers = Wrap::with_elements(books)
                    .spacing(10)
                    .line_spacing(10)
                    .align_items(Alignment::Start);
                scrollable(center(covers).padding(10))
                    .width(Length::Fill)
                    .into()
            }
        };

        column![
            row![
                button("Login").on_press(kobo::Action::Activate.into()),
                space::horizontal(),
                pick_list(
                    self.books.keys().collect::<Vec<_>>(),
                    self.current_series.as_ref(),
                    |e| Message::SeriesSelect(Some(e.clone()))
                )
                .placeholder("Select Series"),
                button(text("X").center()).on_press(Message::SeriesSelect(None)),
                button(text("\u{1F5D8}").center()).on_press(kobo::Action::GetBookList.into()),
            ]
            .spacing(5)
            .padding(10),
            screen
        ]
        .spacing(10)
        .into()
    }
}
