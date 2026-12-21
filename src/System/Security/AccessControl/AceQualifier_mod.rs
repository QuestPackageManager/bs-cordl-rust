use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+AceQualifier")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "AceQualifier")]
    enum AceQualifier: i32 {
        AccessAllowed = 0i32,
        AccessDenied = 1i32,
        SystemAlarm = 3i32,
        SystemAudit = 2i32,
    }
}
