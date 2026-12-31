use super::{Metrics, *};

pub unsafe fn build(s: &Shared) -> (Widget, Metrics) {
    gtk_label_set_line_wrap(s.summary, 0);
    gtk_label_set_max_width_chars(s.summary, -1);
    let shell = gtk_box_new(1, 12);
    gtk_box_pack_start(
        shell,
        styled_label("Purchase Priority", "ppa-heading"),
        0,
        0,
        4,
    );
    let cards = gtk_box_new(0, 12);
    gtk_box_pack_start(shell, cards, 0, 0, 0);
    let card = |title: &str| {
        let panel = gtk_box_new(1, 4);
        style(panel, "ppa-card");
        gtk_box_pack_start(cards, panel, 1, 1, 0);
        gtk_box_pack_start(panel, styled_label(title, "ppa-hint"), 0, 0, 0);
        let value = styled_label("—", "ppa-card-value");
        gtk_box_pack_start(panel, value, 0, 0, 0);
        value
    };
    let metrics = Metrics {
        items: card("Items"),
        budget: card("Available budget"),
        reference: Some(card("Reference date")),
    };
    let workspace = gtk_box_new(1, 8);
    style(workspace, "ppa-card");
    gtk_box_pack_start(shell, workspace, 1, 1, 0);
    gtk_orientable_set_orientation(s.toolbar, 0);
    gtk_box_pack_start(workspace, s.toolbar, 0, 0, 2);
    gtk_box_pack_start(workspace, s.empty, 0, 0, 2);
    gtk_box_pack_start(workspace, s.register, 1, 1, 0);
    gtk_box_pack_end(shell, s.summary, 0, 0, 2);
    (shell, metrics)
}
