use std::ffi::{c_char, c_int, c_uint, c_void};

pub type Widget = *mut c_void;
pub type Ptr = *mut c_void;
pub type GType = usize;

#[repr(C)]
pub struct GdkRectangle {
    pub x: c_int,
    pub y: c_int,
    pub width: c_int,
    pub height: c_int,
}

#[repr(C)]
pub struct TreeIter {
    pub stamp: c_int,
    pub user_data: Ptr,
    pub user_data2: Ptr,
    pub user_data3: Ptr,
}

#[repr(C)]
pub struct GError {
    pub domain: c_uint,
    pub code: c_int,
    pub message: *mut c_char,
}

#[link(name = "libgtk-3.so.0", kind = "dylib", modifiers = "+verbatim")]
extern "C" {
    pub fn gtk_init_check(argc: *mut c_int, argv: *mut *mut *mut c_char) -> c_int;
    pub fn gtk_main();
    pub fn gtk_main_quit();
    pub fn gtk_window_new(kind: c_int) -> Widget;
    pub fn gtk_application_new(application_id: *const c_char, flags: c_uint) -> Ptr;
    pub fn gtk_application_window_new(application: Ptr) -> Widget;
    pub fn gtk_window_set_wmclass(window: Widget, wm_name: *const c_char, wm_class: *const c_char);
    pub fn gtk_window_set_title(window: Widget, title: *const c_char);
    pub fn gtk_window_set_icon(window: Widget, pixbuf: Ptr);
    pub fn gtk_window_set_default_size(window: Widget, width: c_int, height: c_int);
    pub fn gtk_window_set_transient_for(window: Widget, parent: Widget);
    pub fn gtk_window_set_resizable(window: Widget, resizable: c_int);
    pub fn gtk_widget_get_window(widget: Widget) -> Ptr;
    pub fn gtk_widget_get_display(widget: Widget) -> Ptr;
    pub fn gtk_window_set_modal(window: Widget, modal: c_int);
    pub fn gtk_window_set_position(window: Widget, position: c_int);
    pub fn gtk_widget_show_all(widget: Widget);
    pub fn gtk_widget_destroy(widget: Widget);
    pub fn gtk_widget_get_style_context(widget: Widget) -> Ptr;
    pub fn gtk_widget_get_accessible(widget: Widget) -> Ptr;
    pub fn gtk_style_context_add_class(context: Ptr, class_name: *const c_char);
    pub fn gtk_css_provider_new() -> Ptr;
    pub fn gtk_css_provider_load_from_data(
        provider: Ptr,
        data: *const c_char,
        length: isize,
        error: *mut Ptr,
    ) -> c_int;
    pub fn gtk_style_context_add_provider_for_screen(screen: Ptr, provider: Ptr, priority: c_uint);
    pub fn gtk_style_context_remove_provider_for_screen(screen: Ptr, provider: Ptr);
    pub fn gtk_widget_set_tooltip_text(widget: Widget, text: *const c_char);
    pub fn gtk_widget_set_no_show_all(widget: Widget, no_show_all: c_int);
    pub fn gtk_widget_set_visible(widget: Widget, visible: c_int);
    #[cfg(test)]
    #[allow(dead_code)]
    pub fn gtk_widget_get_visible(widget: Widget) -> c_int;
    pub fn gtk_widget_grab_focus(widget: Widget);
    pub fn gtk_widget_add_accelerator(
        widget: Widget,
        signal: *const c_char,
        group: Ptr,
        key: c_uint,
        modifiers: c_uint,
        flags: c_uint,
    );
    pub fn gtk_accel_group_new() -> Ptr;
    pub fn gtk_window_add_accel_group(window: Widget, group: Ptr);
    #[cfg(test)]
    #[allow(dead_code)]
    pub fn gtk_accel_groups_activate(object: Ptr, key: c_uint, modifiers: c_uint) -> c_int;
    pub fn gtk_separator_new(orientation: c_int) -> Widget;
    pub fn gtk_tree_view_set_search_column(view: Widget, column: c_int);
    pub fn gtk_tree_view_get_column(view: Widget, index: c_int) -> Widget;
    pub fn gtk_tree_view_column_set_sizing(column: Widget, sizing: c_int);
    pub fn gtk_tree_view_column_set_fixed_width(column: Widget, width: c_int);
    pub fn gtk_tree_view_column_set_min_width(column: Widget, width: c_int);
    pub fn gtk_tree_view_column_set_resizable(column: Widget, resizable: c_int);
    pub fn gtk_tree_view_column_set_clickable(column: Widget, clickable: c_int);
    pub fn gtk_tree_view_column_set_alignment(column: Widget, alignment: f32);
    pub fn gtk_container_add(container: Widget, widget: Widget);
    pub fn gtk_container_remove(container: Widget, widget: Widget);
    pub fn gtk_widget_get_parent(widget: Widget) -> Widget;
    pub fn gtk_orientable_set_orientation(orientable: Widget, orientation: c_int);
    pub fn gtk_container_set_border_width(container: Widget, width: c_uint);
    pub fn gtk_box_new(orientation: c_int, spacing: c_int) -> Widget;
    pub fn gtk_box_pack_start(
        container: Widget,
        child: Widget,
        expand: c_int,
        fill: c_int,
        padding: c_uint,
    );
    pub fn gtk_box_pack_end(
        container: Widget,
        child: Widget,
        expand: c_int,
        fill: c_int,
        padding: c_uint,
    );
    pub fn gtk_button_new_with_label(label: *const c_char) -> Widget;
    pub fn gtk_label_new(text: *const c_char) -> Widget;
    pub fn gtk_label_set_text(label: Widget, text: *const c_char);
    pub fn gtk_label_set_xalign(label: Widget, alignment: f32);
    pub fn gtk_label_set_line_wrap(label: Widget, wrap: c_int);
    pub fn gtk_label_set_max_width_chars(label: Widget, n_chars: c_int);
    pub fn gtk_entry_new() -> Widget;
    pub fn gtk_entry_set_text(entry: Widget, text: *const c_char);
    pub fn gtk_entry_get_text(entry: Widget) -> *const c_char;
    pub fn gtk_entry_set_max_length(entry: Widget, max: c_int);
    pub fn gtk_editable_set_editable(editable: Widget, is_editable: c_int);
    pub fn gtk_notebook_new() -> Widget;
    pub fn gtk_notebook_append_page(notebook: Widget, child: Widget, tab_label: Widget) -> c_int;
    pub fn gtk_combo_box_text_new() -> Widget;
    pub fn gtk_combo_box_text_remove_all(combo: Widget);
    pub fn gtk_combo_box_text_append_text(combo: Widget, text: *const c_char);
    pub fn gtk_combo_box_set_active(combo: Widget, index: c_int);
    pub fn gtk_combo_box_get_active(combo: Widget) -> c_int;
    pub fn gtk_check_button_new_with_label(label: *const c_char) -> Widget;
    pub fn gtk_toggle_button_set_active(button: Widget, active: c_int);
    pub fn gtk_toggle_button_get_active(button: Widget) -> c_int;
    pub fn gtk_grid_new() -> Widget;
    pub fn gtk_grid_set_row_spacing(grid: Widget, spacing: c_uint);
    pub fn gtk_grid_set_column_spacing(grid: Widget, spacing: c_uint);
    pub fn gtk_grid_attach(
        grid: Widget,
        child: Widget,
        left: c_int,
        top: c_int,
        width: c_int,
        height: c_int,
    );
    pub fn gtk_file_chooser_native_new(
        title: *const c_char,
        parent: Widget,
        action: c_int,
        accept_label: *const c_char,
        cancel_label: *const c_char,
    ) -> Ptr;
    pub fn gtk_file_chooser_set_current_name(chooser: Ptr, name: *const c_char);
    pub fn gtk_file_chooser_set_local_only(chooser: Ptr, local_only: c_int);
    pub fn gtk_file_chooser_set_do_overwrite_confirmation(chooser: Ptr, confirm: c_int);
    pub fn gtk_file_chooser_get_filename(chooser: Ptr) -> *mut c_char;
    pub fn gtk_native_dialog_run(dialog: Ptr) -> c_int;
    pub fn gtk_native_dialog_destroy(dialog: Ptr);
    pub fn gtk_dialog_new() -> Widget;
    pub fn gtk_dialog_get_content_area(dialog: Widget) -> Widget;
    pub fn gtk_dialog_add_button(dialog: Widget, text: *const c_char, response: c_int) -> Widget;
    pub fn gtk_dialog_set_default_response(dialog: Widget, response: c_int);
    pub fn gtk_dialog_run(dialog: Widget) -> c_int;
    pub fn gtk_scrolled_window_new(horizontal: Ptr, vertical: Ptr) -> Widget;
    pub fn gtk_scrolled_window_set_policy(window: Widget, horizontal: c_int, vertical: c_int);
    pub fn gtk_scrolled_window_set_min_content_height(window: Widget, height: c_int);
    pub fn gtk_scrolled_window_set_min_content_width(window: Widget, width: c_int);
    pub fn gtk_list_store_newv(columns: c_int, types: *mut GType) -> Widget;
    pub fn gtk_list_store_clear(store: Widget);
    pub fn gtk_list_store_append(store: Widget, iter: *mut TreeIter);
    pub fn gtk_list_store_set(store: Widget, iter: *mut TreeIter, ...);
    pub fn gtk_tree_view_new_with_model(model: Widget) -> Widget;
    pub fn gtk_tree_view_column_new() -> Widget;
    pub fn gtk_tree_view_column_set_title(column: Widget, title: *const c_char);
    pub fn gtk_tree_view_column_pack_start(column: Widget, cell: Widget, expand: c_int);
    pub fn gtk_tree_view_column_add_attribute(
        column: Widget,
        cell: Widget,
        attribute: *const c_char,
        model_column: c_int,
    );
    pub fn gtk_tree_view_append_column(view: Widget, column: Widget) -> c_int;
    pub fn gtk_tree_view_set_grid_lines(view: Widget, grid_lines: c_int);
    pub fn gtk_cell_renderer_text_new() -> Widget;
    pub fn gtk_tree_view_get_selection(view: Widget) -> Widget;
    pub fn gtk_tree_selection_get_selected(
        selection: Widget,
        model: *mut Widget,
        iter: *mut TreeIter,
    ) -> c_int;
    pub fn gtk_tree_selection_select_iter(selection: Widget, iter: *mut TreeIter);
    pub fn gtk_tree_model_get(model: Widget, iter: *mut TreeIter, ...);
}

#[link(name = "libgdk-3.so.0", kind = "dylib", modifiers = "+verbatim")]
extern "C" {
    pub fn gdk_screen_get_default() -> Ptr;
    pub fn gdk_display_get_monitor_at_window(display: Ptr, window: Ptr) -> Ptr;
    pub fn gdk_display_get_primary_monitor(display: Ptr) -> Ptr;
    pub fn gdk_monitor_get_workarea(monitor: Ptr, area: *mut GdkRectangle);
}

#[link(
    name = "libgdk_pixbuf-2.0.so.0",
    kind = "dylib",
    modifiers = "+verbatim"
)]
extern "C" {
    pub fn gdk_pixbuf_loader_new() -> Ptr;
    pub fn gdk_pixbuf_loader_write(
        loader: Ptr,
        buf: *const u8,
        count: usize,
        error: *mut Ptr,
    ) -> c_int;
    pub fn gdk_pixbuf_loader_close(loader: Ptr, error: *mut Ptr) -> c_int;
    pub fn gdk_pixbuf_loader_get_pixbuf(loader: Ptr) -> Ptr;
}

#[link(name = "libatk-1.0.so.0", kind = "dylib", modifiers = "+verbatim")]
extern "C" {
    pub fn atk_object_set_name(object: Ptr, name: *const c_char);
}

#[link(name = "libgobject-2.0.so.0", kind = "dylib", modifiers = "+verbatim")]
extern "C" {
    pub fn g_type_from_name(name: *const c_char) -> GType;
    pub fn g_object_unref(object: Ptr);
    pub fn g_object_ref(object: Ptr) -> Ptr;
    pub fn g_object_set_data(object: Ptr, key: *const c_char, data: Ptr);
    pub fn g_object_get_data(object: Ptr, key: *const c_char) -> Ptr;
    pub fn g_object_set(object: Ptr, first_property: *const c_char, ...);
    pub fn g_signal_connect_data(
        instance: Ptr,
        signal: *const c_char,
        handler: *const c_void,
        data: Ptr,
        destroy: Option<unsafe extern "C" fn(Ptr, Ptr)>,
        flags: c_uint,
    ) -> u64;
}

#[link(name = "libglib-2.0.so.0", kind = "dylib", modifiers = "+verbatim")]
extern "C" {
    pub fn g_set_prgname(name: *const c_char);
    pub fn g_error_free(error: Ptr);
    pub fn g_free(ptr: Ptr);
    pub fn g_date_time_new_now_local() -> Ptr;
    pub fn g_date_time_format(datetime: Ptr, format: *const c_char) -> *mut c_char;
    pub fn g_date_time_unref(datetime: Ptr);
}

#[link(name = "libgio-2.0.so.0", kind = "dylib", modifiers = "+verbatim")]
extern "C" {
    pub fn g_application_register(application: Ptr, cancellable: Ptr, error: *mut Ptr) -> c_int;
    pub fn g_app_info_launch_default_for_uri(
        uri: *const c_char,
        context: Ptr,
        error: *mut Ptr,
    ) -> c_int;
}
