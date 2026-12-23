use super::*;

pub unsafe fn build(s: &Shared) -> Widget {
    gtk_label_set_line_wrap(s.summary, 0);
    gtk_label_set_max_width_chars(s.summary, -1);
    let shell = gtk_box_new(1, 6);
    gtk_box_pack_start(
        shell,
        styled_label("PURCHASE PRIORITY  /  CONTROL CONSOLE", "ppa-heading"),
        0,
        0,
        2,
    );
    gtk_box_pack_start(shell, styled_label("CONTROL PANEL", "ppa-hint"), 0, 0, 0);
    gtk_orientable_set_orientation(s.toolbar, 0);
    style(s.toolbar, "ppa-toolbar");
    gtk_box_pack_start(shell, s.toolbar, 0, 0, 2);
    gtk_box_pack_start(
        shell,
        styled_label("PRIORITY REGISTER", "ppa-section"),
        0,
        0,
        2,
    );
    gtk_box_pack_start(shell, s.empty, 0, 0, 2);
    gtk_box_pack_start(shell, s.register, 1, 1, 0);
    gtk_box_pack_end(shell, s.summary, 0, 0, 3);
    shell
}
