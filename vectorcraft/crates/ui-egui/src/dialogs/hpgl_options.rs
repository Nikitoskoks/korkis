//! HP-GL Options (Export As → HP-GL).
//!
//! Without the engine's `cad` feature, [`open`] does nothing (HP-GL is never offered as an export
//! format, so it is never reached in practice).

#[cfg(feature = "cad")]
mod imp;
#[cfg(feature = "cad")]
pub(crate) use imp::*;

#[cfg(not(feature = "cad"))]
mod stub {
    use craft::ui::dialog::DialogId;
    use craft::ui::patterns::form_dialogs::DialogFields;
    use serde_json::Value;

    use super::super::export_host::{After, Open};
    use crate::VectorcraftApp;

    pub fn open(_app: &mut VectorcraftApp, _params: &Value) {}

    /// HP-GL Options closed for the save panel its OK asked for. Without `cad` this is never
    /// actually constructed, but [`super::super::export_host::ExportDialogs`] names the type.
    pub(crate) struct Asked;

    pub(crate) fn reopen(_app: &mut VectorcraftApp, _asked: Asked) {}

    pub(crate) fn pen_ask(_app: &mut VectorcraftApp, _id: DialogId, _selection: bool) {}

    pub(crate) fn confirm(_app: &mut VectorcraftApp, _open: &Open, _fields: &DialogFields) -> Result<After, String> {
        Err("HP-GL export isn't available in this build".to_string())
    }
}
#[cfg(not(feature = "cad"))]
pub(crate) use stub::*;
