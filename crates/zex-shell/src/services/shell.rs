use iced::Subscription;

use crate::app::Message;

pub fn subscription() -> Subscription<Message> {
    iced::Subscription::none()
}
