use crate::{
    atoms::Button, atoms::ButtonColor, atoms::ButtonSize, atoms::TextInput, client::query_client,
    prelude::*, route::Route,
};
use std::sync::LazyLock;

use gloo_timers::future::TimeoutFuture;
use wasm_bindgen_futures::spawn_local;

#[derive(Clone, Debug)]
enum TxStatus {
    Idle,
    Building,
    Signing,
    Broadcasting,
    Success(String),
    Failed(String),
}

pub struct ModuleInterface {
    query_collapsed: Mutable<bool>,
    execute_collapsed: Mutable<bool>,
    current_internal_tab: Mutable<String>,
    selected_query_command: Mutable<Option<String>>,
    selected_execute_command: Mutable<Option<String>>,
    query_result: Mutable<Option<String>>,
    denom_input: Mutable<Option<String>>,
    tx_status: Mutable<TxStatus>,
}

impl ModuleInterface {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            query_collapsed: Mutable::new(false),
            execute_collapsed: Mutable::new(false),
            current_internal_tab: Mutable::new("Query".to_string()),
            selected_query_command: Mutable::new(None),
            selected_execute_command: Mutable::new(None),
            query_result: Mutable::new(None),
            denom_input: Mutable::new(None),
            tx_status: Mutable::new(TxStatus::Idle),
        })
    }

    pub fn render(self: Arc<Self>) -> Dom {
        static CONTAINER: LazyLock<String> = LazyLock::new(|| {
            class! {
                .style("display", "flex")
                .style("flex-direction", "column")
                .style("height", "100vh")
            }
        });

        static SIDEBAR: LazyLock<String> = LazyLock::new(|| {
            class! {
                .style("flex-shrink", "0")
                .style("width", "250px")
                .style("background-color", Color::GreyAlt2.hex_str())
                .style("padding", "1rem")
                .style("overflow-y", "auto")
            }
        });

        static CONTENT: LazyLock<String> = LazyLock::new(|| {
            class! {
                .style("flex-grow", "1")
                .style("padding", "1rem")
            }
        });

        static SECTION: LazyLock<String> = LazyLock::new(|| {
            class! {
                .style("margin-bottom", "1rem")
            }
        });

        static SECTION_HEADER: LazyLock<String> = LazyLock::new(|| {
            class! {
                .style("cursor", "pointer")
                .style("font-weight", "bold")
                .style("margin-bottom", "0.5rem")
            }
        });

        static COMMANDS: LazyLock<String> = LazyLock::new(|| {
            class! {
                .style("display", "flex")
                .style("flex-direction", "column")
                .style("gap", "0.5rem")
            }
        });

        let query_commands = vec!["FanToken", "FanTokens", "Params"];
        let execute_commands = vec![
            "Issue",
            "DisableMint",
            "Mint",
            "Burn",
            "SetMinter",
            "SetAuthority",
            "SetUri",
        ];

        html!("div", {
            .class(&*CONTAINER)
            .children([
                html!("div", {
                    .class(&*SIDEBAR)
                    .children([
                        self.render_section("Query", &query_commands, self.query_collapsed.clone()),
                        self.render_section("Execute", &execute_commands, self.execute_collapsed.clone()),
                    ])
                }),
                html!("div", {
                    .class(&*CONTENT)
                    .children([
                        html!("div", {
                            .style("display", "flex")
                            .style("gap", "1rem")
                            .style("margin-bottom", "1rem")
                            .children([
                                Button::new()
                                    .with_text("Query")
                                    .with_size(ButtonSize::Md)
                                    .with_color(ButtonColor::Green)
                                    .with_on_click({
                                        let self_clone = Arc::clone(&self);
                                        move || {
                                            self_clone.current_internal_tab.set("Query".to_string());
                                        }
                                    })
                                    .render(),
                                Button::new()
                                    .with_text("Execute")
                                    .with_size(ButtonSize::Md)
                                    .with_color(ButtonColor::Green)
                                    .with_on_click({
                                        let self_clone = Arc::clone(&self);
                                        move || {
                                            self_clone.current_internal_tab.set("Execute".to_string());
                                        }
                                    })
                                    .render()
                            ])
                        }),
                        html!("div", {
                            .child_signal({
                                let self_clone = Arc::clone(&self);
                                self.current_internal_tab.signal_cloned().map(move |tab| {
                                    if tab == "Query" {
                                        Some(self_clone.render_query_form(self_clone.selected_query_command.clone()))
                                    } else {
                                        Some(self_clone.render_execute_form(self_clone.selected_execute_command.clone()))
                                    }
                                })
                            })
                        })
                    ])
                })
            ])
        })
    }

    fn render_section(
        self: &Arc<Self>,
        title: &str,
        commands: &[&str],
        collapsed: Mutable<bool>,
    ) -> Dom {
        static SECTION: LazyLock<String> = LazyLock::new(|| {
            class! {
                .style("margin-bottom", "1rem")
            }
        });

        static SECTION_HEADER: LazyLock<String> = LazyLock::new(|| {
            class! {
                .style("cursor", "pointer")
                .style("font-weight", "bold")
                .style("margin-bottom", "0.5rem")
            }
        });

        static COMMANDS: LazyLock<String> = LazyLock::new(|| {
            class! {
                .style("display", "flex")
                .style("flex-direction", "column")
                .style("gap", "0.5rem")
            }
        });

        let self_clone = Arc::clone(self);
        let title_clone = title.to_string();

        html!("div", {
            .class(&*SECTION)
            .children([
                html!("div", {
                    .class(&*SECTION_HEADER)
                    .text(&format!("{} {}", if *collapsed.lock_ref() { "+" } else { "-" }, title))
                    .event(clone!(collapsed => move |_: events::Click| {
                        collapsed.set(!*collapsed.lock_ref());
                    }))
                }),
                html!("div", {
                    .class(&*COMMANDS)
                    .style_signal("display", collapsed.signal().map(|c| if c { "none" } else { "flex" }))
                    .children(commands.iter().map(|cmd| {
                        let cmd_clone = (*cmd).to_string();
                        Button::new()
                            .with_text(*cmd)
                            .with_size(ButtonSize::Sm)
                            .with_color(ButtonColor::Green)
                            .with_on_click({
                                let self_clone = Arc::clone(&self_clone);
                                let title_clone = title_clone.clone();
                                let cmd_clone = cmd_clone.clone();
                                move || {
                                    if title_clone == "Query" {
                                        self_clone.selected_query_command.set(Some(cmd_clone.clone()));
                                    } else {
                                        self_clone.selected_execute_command.set(Some(cmd_clone.clone()));
                                    }
                                }
                            })
            .render()
                    }).collect::<Vec<Dom>>())
                })
            ])
        })
    }

    fn render_query_form(self: &Arc<Self>, selected_command: Mutable<Option<String>>) -> Dom {
        static FORM: LazyLock<String> = LazyLock::new(|| {
            class! {
                .style("display", "flex")
                .style("flex-direction", "column")
                .style("gap", "1rem")
            }
        });

        html!("div", {
            .child_signal(selected_command.signal_cloned().map({
                let self_clone = Arc::clone(&self);
                move |cmd| {
                    match cmd.as_deref() {
                        Some("FanToken") => Some(html!("div", {
                            .class(&*FORM)
                            .children([
                                TextInput::new()
                                    .with_placeholder("Enter denom")
                                    .with_on_input({
                                        let self_clone_inner = Arc::clone(&self_clone);
                                        move |value| {
                                            self_clone_inner.denom_input.set(value);
                                        }
                                    })
                                    .render(),
                                Button::new()
                                    .with_text("Query FanToken")
                                    .with_size(ButtonSize::Md)
                                    .with_color(ButtonColor::Green)
                                    .with_on_click({
                                        let self_clone_inner = Arc::clone(&self_clone);
                                        move || {
                                            let denom = self_clone_inner.denom_input.lock_ref().clone().unwrap_or_default();
                                            // Placeholder for query client implementation
                                            let self_clone_spawn = Arc::clone(&self_clone_inner);
                                            spawn_local(async move {
                                                self_clone_spawn.query_result.set(Some(format!("Query for denom: {}", denom)));
                                            });
                                        }
                                    })
                                    .render(),
                                html!("div", {
                                    .child_signal(self_clone.query_result.signal_cloned().map({
                                        move |result| {
                                            result.map(|r| html!("div", { .text(&r) }))
                                        }
                                    }))
                                })
                            ])
                        })),
                        Some("FanTokens") => Some(html!("div", {
                            .class(&*FORM)
                            .children([
                                TextInput::new()
                                    .with_placeholder("Enter authority")
                                    .render(),
                                Button::new()
                                    .with_text("Query FanTokens")
                                    .with_size(ButtonSize::Md)
                                    .with_color(ButtonColor::Green)
                                    .render()
                            ])
                        })),
                        Some("Params") => Some(html!("div", {
                            .class(&*FORM)
                            .children([
                                Button::new()
                                    .with_text("Query Params")
                                    .with_size(ButtonSize::Md)
                                    .with_color(ButtonColor::Green)
                                    .render()
                            ])
                        })),
                        _ => Some(html!("div", { .text("Select a query command from the sidebar") })),
                    }
                }
            }))
        })
    }

    fn render_execute_form(self: &Arc<Self>, selected_command: Mutable<Option<String>>) -> Dom {
        static FORM: LazyLock<String> = LazyLock::new(|| {
            class! {
                .style("display", "flex")
                .style("flex-direction", "column")
                .style("gap", "1rem")
            }
        });

        html!("div", {
            .child_signal(selected_command.signal_cloned().map({
                let self_clone = Arc::clone(&self);
                move |cmd| {
                    match cmd.as_deref() {
                        Some("Issue") => Some(html!("div", {
                            .class(&*FORM)
                            .children([
                                TextInput::new().with_placeholder("Symbol").render(),
                                TextInput::new().with_placeholder("Name").render(),
                                TextInput::new().with_placeholder("Max Supply").render(),
                                TextInput::new().with_placeholder("Authority").render(),
                                TextInput::new().with_placeholder("Minter").render(),
                                TextInput::new().with_placeholder("URI").render(),
                                Button::new()
                                    .with_text("Issue FanToken")
                                    .with_size(ButtonSize::Md)
                                    .with_color(ButtonColor::Green)
                                    .with_on_click({
                                        let self_clone_inner = Arc::clone(&self_clone);
                                        move || {
                                            self_clone_inner.tx_status.set(TxStatus::Building);
                                            let self_clone_spawn = Arc::clone(&self_clone_inner);
                                            spawn_local(async move {
                                                // Simulate building
                                                TimeoutFuture::new(500).await;
                                                self_clone_spawn.tx_status.set(TxStatus::Signing);
                                                TimeoutFuture::new(500).await;
                                                self_clone_spawn.tx_status.set(TxStatus::Broadcasting);
                                                TimeoutFuture::new(1000).await;
                                                self_clone_spawn.tx_status.set(TxStatus::Success("0x1234567890abcdef".to_string()));
                                            });
                                        }
                                    })
                                    .render(),
                                html!("div", {
                                    .child_signal(self_clone.tx_status.signal_cloned().map({
                                        move |status| {
                                            match status {
                                                TxStatus::Idle => None,
                                                TxStatus::Building => Some(html!("div", { .text("Building transaction...") })),
                                                TxStatus::Signing => Some(html!("div", { .text("Signing transaction...") })),
                                                TxStatus::Broadcasting => Some(html!("div", { .text("Broadcasting transaction...") })),
                                                TxStatus::Success(hash) => Some(html!("div", { .text(&format!("Success! Tx Hash: {}", hash)) })),
                                                TxStatus::Failed(err) => Some(html!("div", { .text(&format!("Failed: {}", err)) })),
                                            }
                                        }
                                    }))
                                })
                            ])
                        })),
                        Some("DisableMint") => Some(html!("div", {
                            .class(&*FORM)
                            .children([
                                TextInput::new().with_placeholder("Denom").render(),
                                TextInput::new().with_placeholder("Minter").render(),
                                Button::new()
                                    .with_text("Disable Mint")
                                    .with_size(ButtonSize::Md)
                                    .with_color(ButtonColor::Green)
                                    .render()
                            ])
                        })),
                        Some("Mint") => Some(html!("div", {
                            .class(&*FORM)
                            .children([
                                TextInput::new().with_placeholder("Recipient").render(),
                                TextInput::new().with_placeholder("Coin Amount").render(),
                                TextInput::new().with_placeholder("Denom").render(),
                                TextInput::new().with_placeholder("Minter").render(),
                                Button::new()
                                    .with_text("Mint FanToken")
                                    .with_size(ButtonSize::Md)
                                    .with_color(ButtonColor::Green)
                                    .render()
                            ])
                        })),
                        Some("Burn") => Some(html!("div", {
                            .class(&*FORM)
                            .children([
                                TextInput::new().with_placeholder("Coin Amount").render(),
                                TextInput::new().with_placeholder("Denom").render(),
                                TextInput::new().with_placeholder("Sender").render(),
                                Button::new()
                                    .with_text("Burn FanToken")
                                    .with_size(ButtonSize::Md)
                                    .with_color(ButtonColor::Green)
                                    .render()
                            ])
                        })),
                        Some("SetMinter") => Some(html!("div", {
                            .class(&*FORM)
                            .children([
                                TextInput::new().with_placeholder("Denom").render(),
                                TextInput::new().with_placeholder("Old Minter").render(),
                                TextInput::new().with_placeholder("New Minter").render(),
                                Button::new()
                                    .with_text("Set Minter")
                                    .with_size(ButtonSize::Md)
                                    .with_color(ButtonColor::Green)
                                    .render()
                            ])
                        })),
                        Some("SetAuthority") => Some(html!("div", {
                            .class(&*FORM)
                            .children([
                                TextInput::new().with_placeholder("Denom").render(),
                                TextInput::new().with_placeholder("Old Authority").render(),
                                TextInput::new().with_placeholder("New Authority").render(),
                                Button::new()
                                    .with_text("Set Authority")
                                    .with_size(ButtonSize::Md)
                                    .with_color(ButtonColor::Green)
                                    .render()
                            ])
                        })),
                        Some("SetUri") => Some(html!("div", {
                            .class(&*FORM)
                            .children([
                                TextInput::new().with_placeholder("Authority").render(),
                                TextInput::new().with_placeholder("Denom").render(),
                                TextInput::new().with_placeholder("URI").render(),
                                Button::new()
                                    .with_text("Set URI")
                                    .with_size(ButtonSize::Md)
                                    .with_color(ButtonColor::Green)
                                    .render()
                            ])
                        })),
                        _ => Some(html!("div", { .text("Select an execute command from the sidebar") })),
                    }
                }
            }))
        })
    }
}
