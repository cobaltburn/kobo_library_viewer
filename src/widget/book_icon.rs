use crate::{message::Message, request::book_list::BookMetadata};
use iced::{
    Element, Padding,
    widget::{self, button, center_x, column, container, text},
};

impl BookMetadata {
    pub fn icon(&self, width: u32, text_height: u32) -> Element<'_, Message> {
        let cover = self.cover_image.as_ref().map(|h| widget::image(h));
        button(column![
            container(cover).padding(Padding::default().bottom(5)),
            center_x(text(&self.title))
                .height(text_height)
                .width(width)
                .clip(true)
        ])
        .width(width)
        .on_press(self.action_download_book().into())
        .style(button::text)
        .into()
    }
}
