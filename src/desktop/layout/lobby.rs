//! Art Deco "Grand Lobby": a centered marquee over a register between two piers.
use super::*;

pub unsafe fn build(s: &Shared) -> Widget {
    deco::reset(s);
    let shell = gtk_box_new(1, 6);
    gtk_box_pack_start(shell, deco::crown(), 0, 0, 2);
    gtk_box_pack_start(shell, deco::title(), 0, 0, 0);
    gtk_box_pack_start(shell, deco::centered(s.summary), 0, 0, 0);
    let hall = gtk_box_new(0, 8);
    gtk_box_pack_start(shell, hall, 1, 1, 0);
    let pier = || {
        let column = gtk_box_new(1, 0);
        style(column, "ppa-deco-pier");
        gtk_box_pack_start(hall, column, 0, 0, 0);
    };
    pier();
    let frame = gtk_box_new(1, 0);
    style(frame, "ppa-deco-frame");
    gtk_box_pack_start(hall, frame, 1, 1, 0);
    gtk_box_pack_start(frame, s.empty, 0, 0, 2);
    gtk_box_pack_start(frame, s.register, 1, 1, 0);
    pier();
    gtk_box_pack_start(shell, deco::centered(s.toolbar), 0, 0, 2);
    shell
}
