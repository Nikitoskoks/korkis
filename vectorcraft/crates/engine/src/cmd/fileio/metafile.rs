//! EMF, WMF, PICT and CGM for every path that writes or reads them (`vectorcraft_metafile`):
//! `document.export {format: emf|wmf|pict}`, Export As, `document.open` and File → Place.
//!
//! Without the `metafile` feature, none of this writes or reads one: the `encode_*` functions
//! always fail and the import functions always fail, since nothing can sniff or decode these
//! formats in this build.

#[cfg(feature = "metafile")]
mod imp;
#[cfg(feature = "metafile")]
pub(crate) use imp::*;

#[cfg(not(feature = "metafile"))]
mod stub {
    use serde_json::Value;
    use vectorcraft_doc::Document;

    use super::super::super::{Result, bad};
    use super::super::{Encoded, FormatOption};

    pub(crate) const OPTIONS: &[FormatOption] = &[];

    fn unavailable() -> Result<Encoded> {
        Err(bad("document.export", "EMF/WMF/PICT export isn't available in this build"))
    }

    pub(crate) fn encode_emf(_doc: &Document, _p: &Value, _use_artboards: Option<bool>) -> Result<Encoded> {
        unavailable()
    }

    pub(crate) fn encode_wmf(_doc: &Document, _p: &Value, _use_artboards: Option<bool>) -> Result<Encoded> {
        unavailable()
    }

    pub(crate) fn encode_pict(_doc: &Document, _p: &Value, _use_artboards: Option<bool>) -> Result<Encoded> {
        unavailable()
    }

    pub(crate) fn import(_bytes: &[u8]) -> Result<(Document, Vec<String>)> {
        Err(bad("document.open", "EMF/WMF import isn't available in this build"))
    }

    pub(crate) fn import_pict(_bytes: &[u8]) -> Result<(Document, Vec<String>)> {
        Err(bad("document.open", "PICT import isn't available in this build"))
    }

    pub(crate) fn import_cgm(_bytes: &[u8]) -> Result<(Document, Vec<String>)> {
        Err(bad("document.open", "CGM import isn't available in this build"))
    }
}
#[cfg(not(feature = "metafile"))]
pub(crate) use stub::*;
