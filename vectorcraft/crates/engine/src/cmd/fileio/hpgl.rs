//! HP-GL for every path that writes plot files or places one as art: `document.export {format:
//! hpgl}`, Export As, and `file.place` of an HP-GL plot.
//!
//! Without the `cad` feature, none of this reads or writes a plot: [`encode`] and
//! [`import_to_place_with_limit`] always fail, and [`plots_nothing`] says nothing is left out
//! (there is no plot for anything to be left out of).

#[cfg(feature = "cad")]
mod imp;
#[cfg(feature = "cad")]
pub use imp::*;

#[cfg(not(feature = "cad"))]
mod stub {
    use serde_json::Value;
    use vectorcraft_doc::{Document, Node};

    use super::super::super::{Result, bad};
    use super::super::{Encoded, FormatOption};

    /// `document.formats` lists HP-GL even without the `cad` feature (it just fails to open or
    /// export), so this stays as a real (empty) option list rather than disappearing.
    pub(crate) const OPTIONS: &[FormatOption] = &[];

    pub fn check(_doc: &Document, _p: &Value) -> std::result::Result<(), String> {
        Err("HP-GL export isn't available in this build".to_string())
    }

    pub fn automatic_pens(_doc: &Document, _p: &Value) -> std::result::Result<Vec<String>, String> {
        Ok(Vec::new())
    }

    pub(crate) fn encode(_doc: &Document, _p: &Value, _use_artboards: Option<bool>) -> Result<Encoded> {
        Err(bad("document.export", "HP-GL export isn't available in this build"))
    }

    pub fn plots_nothing(_doc: &Document, _n: &Node) -> bool {
        false
    }

    pub fn import_to_place_with_limit(_bytes: &[u8], _placed: Option<craft_geom::Affine>, _limit: f64) -> std::result::Result<(Document, Vec<String>), String> {
        Err("HP-GL import isn't available in this build".to_string())
    }

    pub(crate) fn import(_bytes: &[u8]) -> Result<(Document, Vec<String>)> {
        Err(bad("document.open", "HP-GL import isn't available in this build"))
    }

    pub(crate) fn is_hpgl(_bytes: &[u8]) -> bool {
        false
    }
}
#[cfg(not(feature = "cad"))]
pub use stub::*;
