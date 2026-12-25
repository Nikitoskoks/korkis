//! Opening and placing DXF and DWG drawings: the `dxf` options `document.open` and `file.place`
//! read, and `document.dxfInfo` for the DXF Import Options dialog.
//!
//! Without the `cad` feature, none of this reads a DXF or DWG drawing: [`specs`] registers no
//! command and [`options`] only rejects an explicit `dxf` param (there is no dialog left to send
//! one).

#[cfg(feature = "cad")]
mod imp;
#[cfg(feature = "cad")]
pub use imp::*;

#[cfg(not(feature = "cad"))]
mod stub {
    use serde_json::Value;

    use super::super::super::{CommandSpec, Result, bad};
    use super::super::pdfimport::DxfImportOptions;

    pub fn specs() -> Vec<CommandSpec> {
        Vec::new()
    }

    pub(crate) fn options(cmd: &str, p: Option<&Value>) -> Result<DxfImportOptions> {
        match p {
            None => Ok(DxfImportOptions::default()),
            Some(v) if v.is_null() => Ok(DxfImportOptions::default()),
            Some(_) => Err(bad(cmd, "DXF/DWG import isn't available in this build")),
        }
    }

    pub(crate) fn missing_image_notes(_missing: &[Value]) -> Vec<String> {
        Vec::new()
    }

    pub(crate) fn import(
        _bytes: &[u8],
        _o: &DxfImportOptions,
        _path: Option<&str>,
    ) -> Result<(vectorcraft_doc::Document, Vec<String>)> {
        Err(bad("document.open", "DXF/DWG import isn't available in this build"))
    }
}
#[cfg(not(feature = "cad"))]
pub use stub::*;
