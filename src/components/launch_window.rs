use super::icon::client_logo_for;
use super::roblox_status::{PROPERTIES_THAT_DECIDE_STATUS, status_text};
use crate::backend;
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

const PULSE_EVERY: Duration = Duration::from_millis(100);

const PROPERTIES_THAT_DECIDE_LAUNCH_FINISHED: [&str; 3] =
    ["busy", "running", "roblox-graphics-started"];
const PROPERTIES_THAT_DECIDE_STOP_BUTTON: [&str; 2] = ["running", "stopping"];

fn launch_finished(state: &AppState) -> bool {
    let roblox_is_open_or_gone = state.roblox_graphics_started() || !state.running();
    !state.busy() && roblox_is_open_or_gone
}

fn has_measurable_progress(state: &AppState) -> bool {
    state.task_progress() > 0.0
}

fn starting_text(state: &AppState) -> String {
    crate::i18n::tr_vars(
        "Starting {client}",
        &[("client", state.current_client().name())],
    )
}

#[derive(Clone)]
struct LaunchProgress {
    title: gtk::Label,
    status: gtk::Label,
    progress_bar: gtk::ProgressBar,
    pulsing: Rc<RefCell<Option<glib::SourceId>>>,
}

impl LaunchProgress {
    fn show(&self, state: &AppState) {
        self.title.set_label(&starting_text(state));
        self.status
            .set_label(&status_text(state, state.current_client()));
        if has_measurable_progress(state) {
            self.progress_bar.set_fraction(state.task_progress());
        }
    }

    fn start_pulsing(&self, state: &AppState) {
        let progress_bar = self.progress_bar.downgrade();
        let state = state.downgrade();
        let pulsing = glib::timeout_add_local(PULSE_EVERY, move || {
            let (Some(progress_bar), Some(state)) = (progress_bar.upgrade(), state.upgrade())
            else {
                return glib::ControlFlow::Break;
            };
            if !has_measurable_progress(&state) {
                progress_bar.pulse();
            }
            glib::ControlFlow::Continue
        });
        self.stop_pulsing();
        self.pulsing.replace(Some(pulsing));
    }

    fn stop_pulsing(&self) {
        if let Some(pulsing) = self.pulsing.take() {
            pulsing.remove();
        }
    }
}

pub fn launch_window(
    app: &adw::Application,
    state: &AppState,
    parent: &adw::ApplicationWindow,
) -> adw::ApplicationWindow {
    let progress = LaunchProgress {
        title: gtk::Label::builder().css_classes(["title-2"]).build(),
        status: gtk::Label::builder()
            .css_classes(["dimmed"])
            .wrap(true)
            .justify(gtk::Justification::Center)
            .build(),
        progress_bar: gtk::ProgressBar::new(),
        pulsing: Rc::default(),
    };

    progress.progress_bar.connect_map(glib::clone!(
        #[strong]
        progress,
        #[weak]
        state,
        move |_| progress.start_pulsing(&state)
    ));
    progress.progress_bar.connect_unmap(glib::clone!(
        #[strong]
        progress,
        move |_| progress.stop_pulsing()
    ));

    let stop_button = gtk::Button::builder()
        .label(crate::i18n::tr("Stop"))
        .css_classes(["destructive-action"])
        .halign(gtk::Align::Center)
        .margin_top(8)
        .build();
    stop_button.connect_clicked(glib::clone!(
        #[weak]
        state,
        move |_| backend::stop(&state)
    ));
    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_STOP_BUTTON,
        glib::clone!(
            #[weak]
            stop_button,
            move |state| stop_button.set_visible(state.running() && !state.stopping())
        ),
    );
    stop_button.set_visible(false);

    let content = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(12)
        .margin_top(32)
        .margin_start(32)
        .margin_end(32)
        .margin_bottom(32)
        .build();
    content.append(&client_logo_for(state, state.current_client(), 64));
    content.append(&progress.title);
    content.append(&progress.status);
    content.append(&progress.progress_bar);
    content.append(&stop_button);

    let toolbar_view = adw::ToolbarView::new();
    toolbar_view.set_content(Some(&content));

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .transient_for(parent)
        .title(starting_text(state))
        .default_width(360)
        .resizable(false)
        .hide_on_close(true)
        .content(&toolbar_view)
        .build();

    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_STATUS,
        glib::clone!(
            #[strong]
            progress,
            #[weak]
            window,
            move |state| {
                progress.show(state);
                window.set_title(Some(&starting_text(state)));
            }
        ),
    );
    state.connect_properties_notify(
        &PROPERTIES_THAT_DECIDE_LAUNCH_FINISHED,
        glib::clone!(
            #[weak]
            window,
            move |state| {
                if launch_finished(state) {
                    window.set_visible(false);
                }
            }
        ),
    );

    window
}
