//! CMX export for every path (`document.export {format: cmx}`, Export As → CMX Options).
//!
//! Without the `metafile` feature, none of this writes a file: [`encode`] always fails.

#[cfg(feature = "metafile")]
mod imp;
#[cfg(feature = "metafile")]
pub(crate) use imp::*;

#[cfg(not(feature = "metafile"))]
mod stub {
    use serde_json::Value;
    use vectorcraft_doc::Document;

    use super::super::super::{Result, bad};
    use super::super::{Encoded, Format, FormatOption};

    pub(crate) const OPTIONS: &[FormatOption] = &[];

    pub(crate) fn encode(_doc: &Document, _f: &Format, _p: &Value, _use_artboards: Option<bool>) -> Result<Encoded> {
        Err(bad("document.export", "CMX export isn't available in this build"))
    }
}
#[cfg(not(feature = "metafile"))]
pub(crate) use stub::*;
