//! Art Deco "Medallions": live item and budget badges beside the marquee.
use super::*;

pub unsafe fn build(s: &Shared) -> (Widget, Metrics) {
    deco::reset(s);
    let shell = gtk_box_new(1, 8);
    let header = gtk_box_new(0, 12);
    gtk_box_pack_start(shell, header, 0, 0, 0);
    let badge = |title: &str| {
        let medallion = gtk_box_new(1, 0);
        style(medallion, "ppa-deco-badge");
        let text = gtk_box_new(1, 0);
        gtk_box_pack_start(medallion, text, 1, 0, 0);
        let name = styled_label(title, "ppa-hint");
        gtk_label_set_xalign(name, 0.5);
        gtk_box_pack_start(text, name, 0, 0, 0);
        let value = styled_label("—", "ppa-deco-value");
        gtk_label_set_xalign(value, 0.5);
        gtk_box_pack_start(text, value, 0, 0, 0);
        (medallion, value)
    };
    let (items_badge, items) = badge("Items");
    let (budget_badge, budget) = badge("Remaining");
    let marquee = gtk_box_new(1, 4);
    gtk_box_pack_start(marquee, deco::crown(), 0, 0, 4);
    gtk_box_pack_start(marquee, deco::title(), 0, 0, 0);
    gtk_box_pack_start(header, items_badge, 0, 0, 0);
    gtk_box_pack_start(header, marquee, 1, 1, 0);
    gtk_box_pack_start(header, budget_badge, 0, 0, 0);
    gtk_box_pack_start(shell, deco::centered(s.toolbar), 0, 0, 0);
    gtk_box_pack_start(shell, s.empty, 0, 0, 0);
    gtk_box_pack_start(shell, s.register, 1, 1, 0);
    gtk_box_pack_end(shell, s.summary, 0, 0, 0);
    let metrics = Metrics {
        items,
        budget,
        reference: None,
    };
    (shell, metrics)
}
