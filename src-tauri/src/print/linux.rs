use gtk::prelude::*;
use poppler::{Document, Permissions};

use crate::language::t;

/// The GTK print dialog, with every page drawn by Poppler into the printer's
/// own drawing surface, so text and lines stay sharp at any resolution.
pub fn show(
    parent: &gtk::ApplicationWindow,
    bytes: &[u8],
    name: &str,
    password: Option<&str>,
) -> Result<(), String> {
    let document = Document::from_bytes(&gtk::glib::Bytes::from(bytes), password)
        .map_err(|error| {
            if error.matches(poppler::Error::Encrypted) {
                t("The PDF is password protected.").to_string()
            } else {
                t("The PDF could not be read for printing.").to_string()
            }
        })?;
    if !document.permissions().contains(Permissions::OK_TO_PRINT) {
        return Err(t("The owner of this PDF does not allow printing.").into());
    }
    let operation = gtk::PrintOperation::new();
    operation.set_job_name(name);
    operation.set_n_pages(document.n_pages().max(1));
    operation.set_embed_page_setup(true);
    // Landscape pages go onto landscape paper.
    let setup_document = document.clone();
    operation.connect_request_page_setup(move |_, _, number, setup| {
        if let Some(page) = setup_document.page(number) {
            let (width, height) = page.size();
            setup.set_orientation(if width > height {
                gtk::PageOrientation::Landscape
            } else {
                gtk::PageOrientation::Portrait
            });
        }
    });
    operation.connect_draw_page(move |_, context, number| {
        let Some(page) = document.page(number) else {
            return;
        };
        let Some(cairo) = context.cairo_context() else {
            return;
        };
        let (width, height) = page.size();
        let (space_x, space_y) = (context.width(), context.height());
        // Shrink to the printable area when needed, never enlarge; keep it centred.
        let scale = (space_x / width).min(space_y / height).min(1.0);
        cairo.translate((space_x - width * scale) / 2.0, (space_y - height * scale) / 2.0);
        cairo.scale(scale, scale);
        page.render_for_printing(&cairo);
    });
    match operation.run(gtk::PrintOperationAction::PrintDialog, Some(parent)) {
        Ok(_) => Ok(()),
        Err(error) => Err(error.to_string()),
    }
}
