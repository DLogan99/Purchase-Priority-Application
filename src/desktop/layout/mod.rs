//! Each workspace owns its arrangement. The register and actions are shared.
mod deco;
mod lobby;
mod medallions;
mod minimal;
mod modern;
mod reactor;
use super::*;

pub struct Chrome {
    host: Widget,
    pub(super) shell: Widget,
    toolbar: Widget,
    register: Widget,
    empty: Widget,
    summary: Widget,
    pub(super) style: UiStyle,
    pub(super) metrics: Option<Metrics>,
}

/// Live value labels for the layouts that show them.
#[derive(Clone, Copy)]
pub struct Metrics {
    items: Widget,
    budget: Widget,
    reference: Option<Widget>,
}

pub struct Shared {
    toolbar: Widget,
    register: Widget,
    empty: Widget,
    summary: Widget,
}

impl Chrome {
    pub unsafe fn new(
        host: Widget,
        toolbar: Widget,
        register: Widget,
        empty: Widget,
        summary: Widget,
        style: UiStyle,
    ) -> Self {
        let shared = Shared {
            toolbar,
            register,
            empty,
            summary,
        };
        let (shell, metrics) = Self::build(style, &shared);
        gtk_box_pack_start(host, shell, 1, 1, 0);
        Self {
            host,
            shell,
            toolbar,
            register,
            empty,
            summary,
            style,
            metrics,
        }
    }

    unsafe fn build(style: UiStyle, shared: &Shared) -> (Widget, Option<Metrics>) {
        match style {
            UiStyle::Reactor => (reactor::build(shared), None),
            UiStyle::Modern => {
                let (shell, metrics) = modern::build(shared);
                (shell, Some(metrics))
            }
            UiStyle::Minimal => (minimal::build(shared), None),
            UiStyle::ArtDecoLobby => (lobby::build(shared), None),
            UiStyle::ArtDecoMedallions => {
                let (shell, metrics) = medallions::build(shared);
                (shell, Some(metrics))
            }
        }
    }

    pub unsafe fn apply(&mut self, style: UiStyle) {
        if self.style == style {
            return;
        }
        // Keep the shared widgets alive while moving them into the new workspace.
        let shared = Shared {
            toolbar: self.toolbar,
            register: self.register,
            empty: self.empty,
            summary: self.summary,
        };
        for widget in [self.toolbar, self.register, self.empty, self.summary] {
            g_object_ref(widget);
            gtk_container_remove(gtk_widget_get_parent(widget), widget);
        }
        gtk_widget_destroy(self.shell);
        let (shell, metrics) = Self::build(style, &shared);
        gtk_box_pack_start(self.host, shell, 1, 1, 0);
        for widget in [self.toolbar, self.register, self.empty, self.summary] {
            g_object_unref(widget);
        }
        self.shell = shell;
        self.metrics = metrics;
        self.style = style;
        gtk_widget_show_all(shell);
    }

    pub unsafe fn update(&self, count: usize, remaining: Option<u64>, date: &str) {
        if let Some(Metrics {
            items,
            budget,
            reference,
        }) = self.metrics
        {
            gtk_label_set_text(items, cs(&count.to_string()).as_ptr());
            let amount = remaining
                .map(|c| format!("${}", money(c)))
                .unwrap_or_else(|| "Not set".into());
            gtk_label_set_text(budget, cs(&amount).as_ptr());
            if let Some(reference) = reference {
                gtk_label_set_text(reference, cs(date).as_ptr());
            }
        }
    }
}
