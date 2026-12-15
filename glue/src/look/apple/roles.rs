// Written by scripts/check-looks.py --fix from ui/looks/apple/symbols.tsv.

use crate::Icons;
use slint::Image;

/// Set each icon to the system's symbol for it. `symbol` gives the picture of
/// the first of the names it's given that this system has. Without one, the
/// icon stays the look's own drawing.
pub(super) fn set(icons: &Icons<'_>, symbol: impl Fn(&[&'static str]) -> Option<Image>) {
    if let Some(image) = symbol(&["person.crop.circle"]) {
        icons.set_account_filled(image);
    }
    if let Some(image) = symbol(&["alarm"]) {
        icons.set_alarm_clock(image);
    }
    if let Some(image) = symbol(&["alarm"]) {
        icons.set_alarm_clock_filled(image);
    }
    if let Some(image) = symbol(&["exclamationmark.triangle"]) {
        icons.set_alert(image);
    }
    if let Some(image) = symbol(&["exclamationmark.circle"]) {
        icons.set_alert_circle(image);
    }
    if let Some(image) = symbol(&["exclamationmark.triangle"]) {
        icons.set_alert_filled(image);
    }
    if let Some(image) = symbol(&["text.aligncenter"]) {
        icons.set_align_center(image);
    }
    if let Some(image) = symbol(&["text.alignleft"]) {
        icons.set_align_left(image);
    }
    if let Some(image) = symbol(&["text.alignright"]) {
        icons.set_align_right(image);
    }
    if let Some(image) = symbol(&["archivebox"]) {
        icons.set_archive(image);
    }
    if let Some(image) = symbol(&["archivebox"]) {
        icons.set_archive_filled(image);
    }
    if let Some(image) = symbol(&["arrow.left"]) {
        icons.set_arrow_left(image);
    }
    if let Some(image) = symbol(&["nosign"]) {
        icons.set_ban(image);
    }
    if let Some(image) = symbol(&["bell"]) {
        icons.set_bell(image);
    }
    if let Some(image) = symbol(&["bell.fill"]) {
        icons.set_bell_filled(image);
    }
    if let Some(image) = symbol(&["bold"]) {
        icons.set_bold(image);
    }
    if let Some(image) = symbol(&["bold"]) {
        icons.set_bold_filled(image);
    }
    if let Some(image) = symbol(&["book"]) {
        icons.set_book(image);
    }
    if let Some(image) = symbol(&["brain"]) {
        icons.set_bot(image);
    }
    if let Some(image) = symbol(&["brain"]) {
        icons.set_bot_filled(image);
    }
    if let Some(image) = symbol(&["macwindow"]) {
        icons.set_browser(image);
    }
    if let Some(image) = symbol(&["building.2"]) {
        icons.set_building_filled(image);
    }
    if let Some(image) = symbol(&["calendar"]) {
        icons.set_calendar(image);
    }
    if let Some(image) = symbol(&["calendar.badge.plus"]) {
        icons.set_calendar_add_filled(image);
    }
    if let Some(image) = symbol(&["calendar"]) {
        icons.set_calendar_filled(image);
    }
    if let Some(image) = symbol(&["calendar.badge.plus"]) {
        icons.set_calendar_plus(image);
    }
    if let Some(image) = symbol(&["checkmark"]) {
        icons.set_check(image);
    }
    if let Some(image) = symbol(&["checkmark.circle"]) {
        icons.set_check_circle(image);
    }
    if let Some(image) = symbol(&["chevron.down"]) {
        icons.set_chevron_down(image);
    }
    if let Some(image) = symbol(&["chevron.left"]) {
        icons.set_chevron_left(image);
    }
    if let Some(image) = symbol(&["chevron.right"]) {
        icons.set_chevron_right(image);
    }
    if let Some(image) = symbol(&["chevron.up"]) {
        icons.set_chevron_up(image);
    }
    if let Some(image) = symbol(&["clock"]) {
        icons.set_clock(image);
    }
    if let Some(image) = symbol(&["clock"]) {
        icons.set_clock_filled(image);
    }
    if let Some(image) = symbol(&["cloud"]) {
        icons.set_cloud_filled(image);
    }
    if let Some(image) = symbol(&["arrow.triangle.2.circlepath.circle"]) {
        icons.set_cloud_sync_filled(image);
    }
    if let Some(image) = symbol(&["chevron.left.forwardslash.chevron.right"]) {
        icons.set_code(image);
    }
    if let Some(image) = symbol(&["chevron.left.forwardslash.chevron.right"]) {
        icons.set_code_filled(image);
    }
    if let Some(image) = symbol(&["square.and.pencil"]) {
        icons.set_compose(image);
    }
    if let Some(image) = symbol(&["square.and.pencil"]) {
        icons.set_compose_filled(image);
    }
    if let Some(image) = symbol(&["person.crop.rectangle.stack"]) {
        icons.set_contacts(image);
    }
    if let Some(image) = symbol(&["person.crop.rectangle.stack"]) {
        icons.set_contacts_filled(image);
    }
    if let Some(image) = symbol(&["circle.lefthalf.filled"]) {
        icons.set_contrast(image);
    }
    if let Some(image) = symbol(&["doc.on.doc"]) {
        icons.set_copy(image);
    }
    if let Some(image) = symbol(&["creditcard"]) {
        icons.set_credit_card(image);
    }
    if let Some(image) = symbol(&["minus"]) {
        icons.set_dash(image);
    }
    if let Some(image) = symbol(&["cylinder.split.1x2"]) {
        icons.set_database(image);
    }
    if let Some(image) = symbol(&["cylinder.split.1x2"]) {
        icons.set_database_filled(image);
    }
    if let Some(image) = symbol(&["arrow.down.to.line"]) {
        icons.set_download(image);
    }
    if let Some(image) = symbol(&["doc"]) {
        icons.set_draft_filled(image);
    }
    if let Some(image) = symbol(&["arrow.up.forward.square"]) {
        icons.set_external_link(image);
    }
    if let Some(image) = symbol(&["eye"]) {
        icons.set_eye(image);
    }
    if let Some(image) = symbol(&["eye.slash"]) {
        icons.set_eye_off(image);
    }
    if let Some(image) = symbol(&["doc"]) {
        icons.set_file(image);
    }
    if let Some(image) = symbol(&["doc.badge.plus"]) {
        icons.set_file_added(image);
    }
    if let Some(image) = symbol(&["doc.zipper"]) {
        icons.set_file_archive_filled(image);
    }
    if let Some(image) = symbol(&["waveform"]) {
        icons.set_file_audio_filled(image);
    }
    if let Some(image) = symbol(&["chevron.left.forwardslash.chevron.right"]) {
        icons.set_file_code_filled(image);
    }
    if let Some(image) = symbol(&["folder"]) {
        icons.set_file_directory(image);
    }
    if let Some(image) = symbol(&["folder"]) {
        icons.set_file_directory_filled(image);
    }
    if let Some(image) = symbol(&["doc"]) {
        icons.set_file_filled(image);
    }
    if let Some(image) = symbol(&["photo"]) {
        icons.set_file_image_filled(image);
    }
    if let Some(image) = symbol(&["tablecells"]) {
        icons.set_file_spreadsheet_filled(image);
    }
    if let Some(image) = symbol(&["doc.text"]) {
        icons.set_file_text_filled(image);
    }
    if let Some(image) = symbol(&["film"]) {
        icons.set_file_video_filled(image);
    }
    if let Some(image) = symbol(&["doc.on.doc"]) {
        icons.set_files(image);
    }
    if let Some(image) = symbol(&["doc.on.doc"]) {
        icons.set_files_filled(image);
    }
    if let Some(image) = symbol(&["line.3.horizontal.decrease.circle"]) {
        icons.set_filter(image);
    }
    if let Some(image) = symbol(&["line.3.horizontal.decrease.circle"]) {
        icons.set_filter_filled(image);
    }
    if let Some(image) = symbol(&["folder.badge.plus"]) {
        icons.set_folder_add(image);
    }
    if let Some(image) = symbol(&["arrow.up.folder", "folder"]) {
        icons.set_folder_move(image);
    }
    if let Some(image) = symbol(&["folder"]) {
        icons.set_folder_open_filled(image);
    }
    if let Some(image) = symbol(&["folder"]) {
        icons.set_folders_filled(image);
    }
    if let Some(image) = symbol(&["textformat"]) {
        icons.set_font(image);
    }
    if let Some(image) = symbol(&["arrowshape.turn.up.right"]) {
        icons.set_forward(image);
    }
    if let Some(image) = symbol(&["gearshape"]) {
        icons.set_gear(image);
    }
    if let Some(image) = symbol(&["gearshape"]) {
        icons.set_gear_filled(image);
    }
    if let Some(image) = symbol(&["globe"]) {
        icons.set_globe(image);
    }
    if let Some(image) = symbol(&["globe"]) {
        icons.set_globe_filled(image);
    }
    if let Some(image) = symbol(&["line.3.horizontal"]) {
        icons.set_grip_vertical(image);
    }
    if let Some(image) = symbol(&["highlighter"]) {
        icons.set_highlight(image);
    }
    if let Some(image) = symbol(&["clock.arrow.circlepath"]) {
        icons.set_history(image);
    }
    if let Some(image) = symbol(&["tray"]) {
        icons.set_inbox_filled(image);
    }
    if let Some(image) = symbol(&["tray.2"]) {
        icons.set_inbox_flectar_filled(image);
    }
    if let Some(image) = symbol(&["tray.full"]) {
        icons.set_inbox_flectar_old_filled(image);
    }
    if let Some(image) = symbol(&["info.circle"]) {
        icons.set_info(image);
    }
    if let Some(image) = symbol(&["info.circle"]) {
        icons.set_info_filled(image);
    }
    if let Some(image) = symbol(&["photo"]) {
        icons.set_insert_image(image);
    }
    if let Some(image) = symbol(&["italic"]) {
        icons.set_italic(image);
    }
    if let Some(image) = symbol(&["italic"]) {
        icons.set_italic_filled(image);
    }
    if let Some(image) = symbol(&["ellipsis"]) {
        icons.set_kebab_horizontal(image);
    }
    if let Some(image) = symbol(&["key"]) {
        icons.set_key(image);
    }
    if let Some(image) = symbol(&["key"]) {
        icons.set_key_filled(image);
    }
    if let Some(image) = symbol(&["keyboard"]) {
        icons.set_keyboard_filled(image);
    }
    if let Some(image) = symbol(&["translate", "character.bubble"]) {
        icons.set_languages(image);
    }
    if let Some(image) = symbol(&["translate", "character.bubble"]) {
        icons.set_languages_filled(image);
    }
    if let Some(image) = symbol(&["link"]) {
        icons.set_link(image);
    }
    if let Some(image) = symbol(&["link"]) {
        icons.set_link_filled(image);
    }
    if let Some(image) = symbol(&["line.3.horizontal.decrease"]) {
        icons.set_list_filter(image);
    }
    if let Some(image) = symbol(&["text.badge.plus"]) {
        icons.set_list_filter_plus(image);
    }
    if let Some(image) = symbol(&["list.number"]) {
        icons.set_list_ordered(image);
    }
    if let Some(image) = symbol(&["list.bullet"]) {
        icons.set_list_unordered(image);
    }
    if let Some(image) = symbol(&["lock"]) {
        icons.set_lock(image);
    }
    if let Some(image) = symbol(&["envelope"]) {
        icons.set_mail(image);
    }
    if let Some(image) = symbol(&["checkmark.message"]) {
        icons.set_mail_check(image);
    }
    if let Some(image) = symbol(&["envelope"]) {
        icons.set_mail_filled(image);
    }
    if let Some(image) = symbol(&["envelope.open"]) {
        icons.set_mail_open(image);
    }
    if let Some(image) = symbol(&["envelope.open"]) {
        icons.set_mail_open_filled(image);
    }
    if let Some(image) = symbol(&["xmark.bin"]) {
        icons.set_mail_x(image);
    }
    if let Some(image) = symbol(&["paperplane"]) {
        icons.set_paper_airplane(image);
    }
    if let Some(image) = symbol(&["paperplane"]) {
        icons.set_paper_airplane_filled(image);
    }
    if let Some(image) = symbol(&["paperclip"]) {
        icons.set_paperclip(image);
    }
    if let Some(image) = symbol(&["paperclip"]) {
        icons.set_paperclip_filled(image);
    }
    if let Some(image) = symbol(&["pencil"]) {
        icons.set_pencil(image);
    }
    if let Some(image) = symbol(&["person.2"]) {
        icons.set_people(image);
    }
    if let Some(image) = symbol(&["person.2"]) {
        icons.set_people_filled(image);
    }
    if let Some(image) = symbol(&["person.badge.plus"]) {
        icons.set_person_add_filled(image);
    }
    if let Some(image) = symbol(&["plus"]) {
        icons.set_plus(image);
    }
    if let Some(image) = symbol(&["printer"]) {
        icons.set_printer(image);
    }
    if let Some(image) = symbol(&["qrcode"]) {
        icons.set_qr_code(image);
    }
    if let Some(image) = symbol(&["text.quote"]) {
        icons.set_quote(image);
    }
    if let Some(image) = symbol(&["arrow.uturn.forward"]) {
        icons.set_redo(image);
    }
    if let Some(image) = symbol(&["eraser"]) {
        icons.set_remove_formatting(image);
    }
    if let Some(image) = symbol(&["arrowshape.turn.up.left"]) {
        icons.set_reply(image);
    }
    if let Some(image) = symbol(&["arrowshape.turn.up.left.2"]) {
        icons.set_reply_all(image);
    }
    if let Some(image) = symbol(&["qrcode.viewfinder"]) {
        icons.set_scan_qr(image);
    }
    if let Some(image) = symbol(&["arrow.up.left.and.arrow.down.right"]) {
        icons.set_screen_full(image);
    }
    if let Some(image) = symbol(&["arrow.up.left.and.arrow.down.right"]) {
        icons.set_screen_full_filled(image);
    }
    if let Some(image) = symbol(&["arrow.down.right.and.arrow.up.left"]) {
        icons.set_screen_normal(image);
    }
    if let Some(image) = symbol(&["magnifyingglass"]) {
        icons.set_search(image);
    }
    if let Some(image) = symbol(&["magnifyingglass"]) {
        icons.set_search_filled(image);
    }
    if let Some(image) = symbol(&["square.and.arrow.up"]) {
        icons.set_share(image);
    }
    if let Some(image) = symbol(&["shield"]) {
        icons.set_shield(image);
    }
    if let Some(image) = symbol(&["sidebar.left"]) {
        icons.set_sidebar_collapse(image);
    }
    if let Some(image) = symbol(&["sidebar.left"]) {
        icons.set_sidebar_expand(image);
    }
    if let Some(image) = symbol(&["person.badge.key"]) {
        icons.set_sign_in(image);
    }
    if let Some(image) = symbol(&["slider.horizontal.3"]) {
        icons.set_sliders_filled(image);
    }
    if let Some(image) = symbol(&["sparkles"]) {
        icons.set_sparkles(image);
    }
    if let Some(image) = symbol(&["sparkles"]) {
        icons.set_sparkles_filled(image);
    }
    if let Some(image) = symbol(&["square.stack.3d.up"]) {
        icons.set_stack_filled(image);
    }
    if let Some(image) = symbol(&["star"]) {
        icons.set_star(image);
    }
    if let Some(image) = symbol(&["star.fill"]) {
        icons.set_star_filled(image);
    }
    if let Some(image) = symbol(&["strikethrough"]) {
        icons.set_strikethrough(image);
    }
    if let Some(image) = symbol(&["strikethrough"]) {
        icons.set_strikethrough_filled(image);
    }
    if let Some(image) = symbol(&["arrow.triangle.2.circlepath"]) {
        icons.set_sync(image);
    }
    if let Some(image) = symbol(&["tag"]) {
        icons.set_tag_filled(image);
    }
    if let Some(image) = symbol(&["paintpalette"]) {
        icons.set_text_color(image);
    }
    if let Some(image) = symbol(&["textformat.size"]) {
        icons.set_text_size(image);
    }
    if let Some(image) = symbol(&["trash"]) {
        icons.set_trash(image);
    }
    if let Some(image) = symbol(&["trash"]) {
        icons.set_trash_filled(image);
    }
    if let Some(image) = symbol(&["textformat.alt"]) {
        icons.set_typography(image);
    }
    if let Some(image) = symbol(&["textformat.alt"]) {
        icons.set_typography_filled(image);
    }
    if let Some(image) = symbol(&["arrow.uturn.backward"]) {
        icons.set_undo(image);
    }
    if let Some(image) = symbol(&["arrow.up.to.line"]) {
        icons.set_upload(image);
    }
    if let Some(image) = symbol(&["xmark"]) {
        icons.set_x(image);
    }
    if let Some(image) = symbol(&["plus.magnifyingglass"]) {
        icons.set_zoom_in(image);
    }
    if let Some(image) = symbol(&["minus.magnifyingglass"]) {
        icons.set_zoom_out(image);
    }
}
