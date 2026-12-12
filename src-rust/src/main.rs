mod fast_flags;

use iced::widget::{button, column, container, row, scrollable, text, text_input};
use iced::{application, Element, Length, Theme};

fn main() -> iced::Result {
    application("AppleBlox", update, view)
        .theme(|_| Theme::Dark)
        .window_size(iced::Size::new(1150.0, 720.0))
        .resizable(false)
        .run()
}

#[derive(Default)]
struct AppleBlox {
    page: Page,
    status: Option<String>,
    flag_input: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Page {
    #[default]
    Quickplay,
    Account,
    Integrations,
    Behavior,
    Engine,
    Mods,
    Appearance,
    Misc,
    Info,
    FlagEditor,
    Workshop,
    Developer,
}

impl Page {
    const ALL: [Self; 12] = [
        Self::Quickplay,
        Self::Account,
        Self::Integrations,
        Self::Behavior,
        Self::Engine,
        Self::Mods,
        Self::Appearance,
        Self::Misc,
        Self::Info,
        Self::FlagEditor,
        Self::Workshop,
        Self::Developer,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Quickplay => "Quickplay",
            Self::Account => "Account",
            Self::Integrations => "Integrations",
            Self::Behavior => "Behavior",
            Self::Engine => "Engine",
            Self::Mods => "Mods",
            Self::Appearance => "Appearance",
            Self::Misc => "Misc",
            Self::Info => "Info",
            Self::FlagEditor => "FastFlags",
            Self::Workshop => "Workshop",
            Self::Developer => "Developer",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::Quickplay => "Your recent games at a glance.",
            Self::Account => "Account connection and region preferences.",
            Self::Integrations => "Discord presence and connected services.",
            Self::Behavior => "Roblox installation and launch behavior.",
            Self::Engine => "Client engine options and FastFlags.",
            Self::Mods => "Custom textures and supported client modifications.",
            Self::Appearance => "Customize the look of AppleBlox.",
            Self::Misc => "Additional launcher settings and utilities.",
            Self::Info => "Version information, documentation, and credits.",
            Self::FlagEditor => "Inspect and manage Roblox client FastFlags.",
            Self::Workshop => "Browse and manage community content.",
            Self::Developer => "Diagnostics and development tools.",
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    Navigate(Page),
    LaunchRoblox,
    RefreshGames,
    OpenFastFlags,
    FlagInputChanged(String),
    ValidateFastFlag,
}

fn update(app: &mut AppleBlox, message: Message) {
    app.status = None;
    match message {
        Message::Navigate(page) => app.page = page,
        Message::LaunchRoblox => {
            app.status = Some("Roblox launching has not been ported yet.".to_string());
        }
        Message::RefreshGames => {
            app.status = Some("Recent-game loading has not been ported yet.".to_string());
        }
        Message::OpenFastFlags => app.page = Page::FlagEditor,
        Message::FlagInputChanged(value) => app.flag_input = value,
        Message::ValidateFastFlag => {
            let name = app.flag_input.trim();
            if name.is_empty() {
                app.status = Some("Enter a FastFlag name to validate.".to_string());
            } else {
                let flags =
                    serde_json::Map::from_iter([(name.to_string(), serde_json::Value::Null)]);
                let result = fast_flags::validate_batch(&flags);
                app.status = Some(if result.valid_flags.contains_key(name) {
                    format!("{name} is allowlisted.")
                } else {
                    format!("{name} is not allowlisted.")
                });
            }
        }
    }
}

fn view(app: &AppleBlox) -> Element<'_, Message> {
    let navigation = Page::ALL.into_iter().fold(column![], |items, page| {
        let label = if page == app.page {
            format!("›  {}", page.label())
        } else {
            format!("   {}", page.label())
        };

        items.push(
            button(text(label).size(15))
                .width(Length::Fill)
                .padding([10, 12])
                .on_press(Message::Navigate(page)),
        )
    });

    let sidebar = container(
        column![
            text("AppleBlox").size(25),
            text("ROBLOX LAUNCHER").size(11),
            navigation,
            text("v0.9.0").size(12),
        ]
        .spacing(12),
    )
    .width(Length::Fixed(220.0))
    .height(Length::Fill)
    .padding(18);

    let mut page_content = column![
        text(app.page.label()).size(32),
        text(app.page.description()).size(16)
    ]
    .spacing(18);

    if app.page == Page::Quickplay {
        page_content = page_content.push(
            row![
                button("Refresh").on_press(Message::RefreshGames),
                button("Launch Roblox").on_press(Message::LaunchRoblox),
            ]
            .spacing(10),
        );
    } else if app.page == Page::Engine {
        page_content = page_content.push(button("Open FastFlags").on_press(Message::OpenFastFlags));
    } else if app.page == Page::FlagEditor {
        page_content = page_content.push(text(format!(
            "{} FastFlags are currently allowlisted for validation.",
            fast_flags::allowed_flags().len()
        )));
        page_content = page_content.push(
            row![
                text_input("FastFlag name", &app.flag_input).on_input(Message::FlagInputChanged),
                button("Validate").on_press(Message::ValidateFastFlag),
            ]
            .spacing(10),
        );
    }

    page_content = page_content.push(
        container(
            column![
                text("Rust rewrite in progress").size(20),
                text("This screen is part of the new iced interface. Its launcher features are still being ported."),
            ]
            .spacing(8),
        )
        .width(Length::Fill)
        .padding(18),
    );

    if let Some(status) = &app.status {
        page_content = page_content.push(text(status).size(14));
    }

    let content = container(scrollable(page_content).height(Length::Fill))
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(28);

    container(row![sidebar, content].height(Length::Fill))
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(14)
        .into()
}
