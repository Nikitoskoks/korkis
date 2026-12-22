//! DXF and DWG export for every path (`document.export {format: dxf|dwg}`, `document.exportDxf`,
//! Export As → DXF Options and DWG Options).
//!
//! Without the `cad` feature, none of this writes a drawing: [`specs`] registers no command,
//! [`encode`] always fails, and the read-only/unsupported hints ([`unsupported`],
//! [`read_only_hint`], [`write_hint`]) say nothing, since DXF/DWG/PageMaker aren't formats here.

#[cfg(feature = "cad")]
mod imp;
#[cfg(feature = "cad")]
pub use imp::*;

#[cfg(not(feature = "cad"))]
mod stub {
    use serde_json::Value;
    use vectorcraft_doc::Document;

    use super::super::super::{CommandSpec, Result, bad};
    use super::super::{Encoded, FormatOption};

    pub fn specs() -> Vec<CommandSpec> {
        Vec::new()
    }

    /// The DXF options `document.formats` lists. Without `cad`, empty.
    pub(crate) const OPTIONS: &[FormatOption] = &[];
    /// The DWG options `document.formats` lists. Without `cad`, empty.
    pub(crate) const DWG_OPTIONS: &[FormatOption] = &[];

    /// A format that can be neither opened nor written, and what to use instead.
    #[derive(Clone, Copy, Debug)]
    pub struct Unsupported {
        pub id: &'static str,
        pub label: &'static str,
        pub extensions: &'static [&'static str],
        pub hint: &'static str,
    }

    impl Unsupported {
        pub fn to_json(&self) -> Value {
            serde_json::json!({ "id": self.id, "label": self.label, "extensions": self.extensions, "hint": self.hint })
        }
    }

    pub const UNSUPPORTED: &[Unsupported] = &[];

    pub fn unsupported(_id_or_ext: &str) -> Option<&'static Unsupported> {
        None
    }

    pub fn read_only_hint(_id_or_ext: &str) -> Option<&'static str> {
        None
    }

    pub fn write_hint(_id_or_ext: &str) -> Option<&'static str> {
        None
    }

    pub fn check(_p: &Value) -> std::result::Result<(), String> {
        Err("DXF/DWG export isn't available in this build".to_string())
    }

    pub(crate) fn encode(_doc: &Document, _p: &Value, _use_artboards: Option<bool>, _dwg: bool) -> Result<Encoded> {
        Err(bad("document.export", "DXF/DWG export isn't available in this build"))
    }
}
#[cfg(not(feature = "cad"))]
pub use stub::*;
