use crate::{message::Message, request::book_list::BookMetadata};
use iced::{
    Element, Padding,
    widget::{self, button, center_x, column, container, text},
};
use iced_aw::ContextMenu;

impl BookMetadata {
    pub fn icon(&self, width: u32, text_height: u32) -> Element<'_, Message> {
        let icon = button(column![
            self.cover_image.as_ref().map(
                |handle| container(widget::image(handle)).padding(Padding::default().bottom(5))
            ),
            center_x(text(&self.title))
                .height(text_height)
                .width(width)
                .clip(true)
        ])
        .style(button::text);

        let download = self.action_download_book();

        ContextMenu::new(container(icon).width(width), move || {
            container(column![
                button(text("download").center())
                    .style(button::text)
                    .on_press(download.clone().into())
            ])
            .style(container::secondary)
            .into()
        })
        .into()
    }
}
