use objc2::{rc::Retained, AllocAnyThread, MainThreadMarker};
use objc2_app_kit::{NSPrintInfo, NSPrintOperation, NSWindow};
use objc2_foundation::{NSCopying, NSData, NSString};
use objc2_pdf_kit::{PDFDocument, PDFPrintScalingMode};

use crate::language::t;

pub fn show(
    window: &NSWindow,
    bytes: &[u8],
    name: &str,
    password: Option<&str>,
) -> Result<(), String> {
    let main_thread =
        MainThreadMarker::new().ok_or(t("Printing did not start on the main thread."))?;
    let operation = operation(bytes, name, password, main_thread)?;
    // A sheet on the window: the page stays responsive while the panel is open.
    unsafe {
        operation.runOperationModalForWindow_delegate_didRunSelector_contextInfo(
            window,
            None,
            None,
            std::ptr::null_mut(),
        );
    }
    Ok(())
}

fn operation(
    bytes: &[u8],
    name: &str,
    password: Option<&str>,
    main_thread: MainThreadMarker,
) -> Result<Retained<NSPrintOperation>, String> {
    let data = NSData::with_bytes(bytes);
    let document = unsafe { PDFDocument::initWithData(PDFDocument::alloc(), &data) }
        .ok_or(t("The PDF could not be read for printing."))?;
    unsafe {
        if document.isLocked()
            && !password
                .is_some_and(|password| document.unlockWithPassword(&NSString::from_str(password)))
        {
            return Err(t("The PDF is password protected.").into());
        }
        if !document.allowsPrinting() {
            return Err(t("The owner of this PDF does not allow printing.").into());
        }
        // A copy, so choices made here do not leak into the shared settings.
        let info: Retained<NSPrintInfo> = NSPrintInfo::sharedPrintInfo().copy();
        let operation = document
            .printOperationForPrintInfo_scalingMode_autoRotate(
                Some(&info),
                PDFPrintScalingMode::PageScaleDownToFit,
                true,
                main_thread,
            )
            .ok_or(t("The macOS print window could not be opened."))?;
        operation.setJobTitle(Some(&NSString::from_str(name)));
        operation.setShowsPrintPanel(true);
        operation.setShowsProgressPanel(true);
        Ok(operation)
    }
}
