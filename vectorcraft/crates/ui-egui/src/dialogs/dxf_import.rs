//! DXF Import Options: the dialog Open and Place show for a DXF or DWG drawing (layout, scale or
//! fit, lineweights, centring, merged layers, external references).
//!
//! Without the engine's `cad` feature, nothing here reads a DXF or DWG drawing: [`offer`] and
//! [`convert_in_background`] always say no, so files of these formats fall through (and, with no
//! `cad` format registered, nothing claims them to begin with).

#[cfg(feature = "cad")]
mod imp;
#[cfg(feature = "cad")]
pub(crate) use imp::*;

#[cfg(not(feature = "cad"))]
mod stub {
    use serde_json::Value;
    use vectorcraft_engine::cmd::fileio;

    use crate::VectorcraftApp;

    pub const KIND: &str = "dxfImport";

    pub(crate) fn is_drawing_ext(ext: &str) -> bool {
        ext == "dxf" || is_dwg_ext(ext)
    }

    pub(crate) fn is_dwg_ext(ext: &str) -> bool {
        fileio::readable_format(ext).is_some_and(|f| fileio::reads_as_dwg(f.id))
    }

    pub fn offer(_app: &mut VectorcraftApp, _name: &str, _bytes: &[u8], _path: Option<String>, _place: Option<&Value>) -> bool {
        false
    }

    pub fn convert_in_background(_app: &mut VectorcraftApp, _name: &str, _bytes: &[u8], _path: Option<String>, _place: Option<&Value>) -> bool {
        false
    }

    pub fn convert_place_in_background(_app: &mut VectorcraftApp, _p: &Value) -> bool {
        false
    }

    pub fn offer_place(_app: &mut VectorcraftApp, _p: &Value) -> bool {
        false
    }

    pub fn last_options(_app: &VectorcraftApp, _p: &Value) -> Option<Value> {
        None
    }

    pub fn remembered(_app: &VectorcraftApp) -> Value {
        Value::Object(Default::default())
    }

    pub(crate) fn pump(_app: &mut VectorcraftApp, _ctx: &egui::Context) {}
}
#[cfg(not(feature = "cad"))]
pub(crate) use stub::*;
