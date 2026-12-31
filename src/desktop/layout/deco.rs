//! Pieces shared by the Art Deco workspaces.
use super::*;

/// Keeps a widget at its natural width in the middle of a row.
pub unsafe fn centered(widget: Widget) -> Widget {
    let row = gtk_box_new(0, 0);
    gtk_box_pack_start(row, widget, 1, 0, 0);
    row
}

/// The stepped bars above the title. CSS sets their widths.
pub unsafe fn crown() -> Widget {
    let bars = gtk_box_new(1, 3);
    for class in [
        "ppa-deco-bar-short",
        "ppa-deco-bar-mid",
        "ppa-deco-bar-long",
    ] {
        let bar = gtk_box_new(0, 0);
        style(bar, "ppa-deco-bar");
        style(bar, class);
        gtk_box_pack_start(bars, centered(bar), 0, 0, 0);
    }
    bars
}

pub unsafe fn title() -> Widget {
    centered(styled_label("PURCHASE PRIORITY", "ppa-deco-title"))
}

/// Undo the shared-widget changes made by other layouts.
pub unsafe fn reset(s: &Shared) {
    gtk_label_set_line_wrap(s.summary, 0);
    gtk_label_set_max_width_chars(s.summary, -1);
    gtk_orientable_set_orientation(s.toolbar, 0);
}
