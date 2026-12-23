use super::*;

pub unsafe fn build(s: &Shared) -> Widget {
    gtk_label_set_line_wrap(s.summary, 1);
    gtk_label_set_max_width_chars(s.summary, 34);
    let shell = gtk_box_new(0, 14);
    let sidebar = gtk_box_new(1, 8);
    gtk_box_pack_start(shell, sidebar, 0, 0, 0);
    gtk_box_pack_start(
        sidebar,
        styled_label("Purchase Priority", "ppa-compact-title"),
        0,
        0,
        4,
    );
    gtk_orientable_set_orientation(s.toolbar, 1);
    gtk_box_pack_start(sidebar, s.toolbar, 0, 0, 0);
    gtk_box_pack_end(sidebar, s.summary, 0, 0, 0);
    let content = gtk_box_new(1, 4);
    gtk_box_pack_start(shell, content, 1, 1, 0);
    gtk_box_pack_start(content, s.empty, 0, 0, 2);
    gtk_box_pack_start(content, s.register, 1, 1, 0);
    shell
}
