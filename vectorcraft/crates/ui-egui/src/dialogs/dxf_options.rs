//! DXF Options (Export As → DXF Options) and DWG Options (Export As → DWG Options).
//!
//! Without the engine's `cad` feature, [`open`] does nothing (DXF and DWG are never offered as
//! export formats, so it is never reached in practice).

#[cfg(feature = "cad")]
mod imp;
#[cfg(feature = "cad")]
pub(crate) use imp::*;

#[cfg(not(feature = "cad"))]
mod stub {
    use craft::ui::patterns::form_dialogs::DialogFields;
    use serde_json::Value;

    use super::super::export_host::{After, Open};
    use crate::VectorcraftApp;

    pub fn open(_app: &mut VectorcraftApp, _params: &Value) {}

    pub(super) fn confirm(_app: &mut VectorcraftApp, _open: &Open, _fields: &DialogFields) -> Result<After, String> {
        Err("DXF/DWG export isn't available in this build".to_string())
    }
}
#[cfg(not(feature = "cad"))]
pub(crate) use stub::*;
