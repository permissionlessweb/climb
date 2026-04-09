use std::sync::LazyLock;

use crate::{atoms::Button, atoms::ButtonColor, atoms::ButtonSize, prelude::*, route::Route};

pub struct ModuleTabs {}

impl ModuleTabs {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {})
    }

    pub fn render(self: Arc<Self>) -> Dom {
        static CONTAINER: LazyLock<String> = LazyLock::new(|| {
            class! {
                .style("display", "flex")
                .style("justify-content", "center")
                .style("gap", "1rem")
                .style("padding", "1rem")
                .style("background-color", Color::GreyAlt2.hex_str())
            }
        });

        let modules = vec![("SmartAccount", Route::ModuleSmartAccount)];

        html!("div", {
            .class(&*CONTAINER)
            .children(modules.into_iter().map(|(name, route)| {
                let route_clone = route.clone();
                let selected_sig = Route::signal().map(move |current| current == route_clone);
                let route_clone_for_click = route.clone();
                Button::new()
                    .with_text(name)
                    .with_size(ButtonSize::Md)
                    .with_color(ButtonColor::Green)
                    .with_on_click(move || route_clone_for_click.go_to_url())
                    .with_mixin(move |dom| {
                        dom.class_signal("selected", selected_sig)
                    })
                    .render()
            }).collect::<Vec<Dom>>())
        })
    }
}
