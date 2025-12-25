use iced::widget::{Column, Text};
use iced::{Application, Command, Element, Settings};
fn main() {
    App::run(Settings::default());
}
struct App;

#[derive(Debug, Clone)]
enum Message {}

impl Application for App {
    type Executor = iced::executor::Default;
    type Message = Message;
    type Theme = iced::Theme;
    type Flags = ();

    fn new(_: ()) -> (Self, Command<Message>) {
        (App, Command::none())
    }
    fn title(&self) -> String {
        String::from("Simple Iced App")
    }
    fn update(&mut self, _message: Message) -> Command<Message> {
        Command::none()
    }
    fn view(&self) -> Element<Message> {
        Column::new()
            .push(Text::new("Hello, Iced!"))
            .push(Text::new("public key : "))
            .into()
    }
}
