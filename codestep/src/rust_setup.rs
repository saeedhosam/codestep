use crate::CodeStepApp;
use codestep::sandbox::{RustSetupError, check_rust_setup};
use gpui::{Context, Div, FontWeight, div, prelude::*, px};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::{ActiveTheme as _, Sizable as _};

#[derive(Default)]
pub(crate) enum SetupState {
    #[default]
    Idle,
    Checking,
    Finished(Result<(), RustSetupError>),
}

impl CodeStepApp {
    pub(crate) fn render_rust_setup(&self, cx: &mut Context<Self>) -> Div {
        let checking = matches!(self.rust_setup, SetupState::Checking);
        let label = match self.rust_setup {
            SetupState::Idle | SetupState::Checking => "Check Rust setup",
            SetupState::Finished(_) => "Check again",
        };
        let theme = cx.theme();
        let (status, color) = match &self.rust_setup {
            SetupState::Idle => (
                "Check Cargo, rustc, and the linker before your first run.".into(),
                theme.muted_foreground,
            ),
            SetupState::Checking => (
                "Checking the Rust toolchain…".into(),
                theme.muted_foreground,
            ),
            SetupState::Finished(Ok(())) => (
                "Rust is ready. Cargo, rustc, and the linker all worked.".into(),
                theme.success,
            ),
            SetupState::Finished(Err(error)) => (setup_message(error), theme.warning),
        };
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_3()
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_sm()
                    .child("Rust setup"),
            )
            .child(
                div()
                    .min_w(px(160.))
                    .flex_1()
                    .text_sm()
                    .text_color(color)
                    .child(status),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        Button::new("check-rust-setup")
                            .outline()
                            .small()
                            .rounded(px(0.0))
                            .label(label)
                            .loading(checking)
                            .on_click(cx.listener(|this, _, _, cx| {
                                if matches!(this.rust_setup, SetupState::Checking) {
                                    return;
                                }
                                this.rust_setup = SetupState::Checking;
                                cx.notify();
                                cx.spawn(async move |this, cx| {
                                    let result =
                                        cx.background_spawn(async { check_rust_setup() }).await;
                                    let _ = this.update(cx, |this, cx| {
                                        this.rust_setup = SetupState::Finished(result);
                                        cx.notify();
                                    });
                                })
                                .detach();
                            })),
                    )
                    .when(
                        matches!(
                            self.rust_setup,
                            SetupState::Finished(Err(RustSetupError::Tool { .. }))
                        ),
                        |row| {
                            row.child(
                                Button::new("install-rust")
                                    .ghost()
                                    .small()
                                    .label("Install Rust")
                                    .on_click(|_, _, cx| {
                                        cx.open_url("https://rustup.rs/");
                                    }),
                            )
                        },
                    ),
            )
    }
}

fn setup_message(error: &RustSetupError) -> String {
    match error {
        RustSetupError::Tool { name, detail } => {
            format!(
                "Could not run {name}. Install or update Rust with rustup, then restart CodeStep so it picks up your PATH. {detail}"
            )
        }
        RustSetupError::Link(detail) => {
            let fix = if cfg!(target_os = "windows") {
                "Install the Visual Studio C++ build tools and Windows SDK."
            } else if cfg!(target_os = "macos") {
                "Install the Xcode Command Line Tools with xcode-select --install."
            } else {
                "Install your distribution’s C toolchain, such as build-essential on Debian or Ubuntu."
            };
            format!(
                "Rust could not build a small Rust 2024 program. Use Rust 1.85 or newer and check your linker. {fix} {detail}"
            )
        }
        RustSetupError::Probe(detail) => {
            format!(
                "Could not create the temporary setup project. Check your temporary directory and try again. {detail}"
            )
        }
    }
}
