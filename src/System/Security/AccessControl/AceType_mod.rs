use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+AceType")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "AceType")]
    enum AceType: u8 {
        AccessAllowed = 0u8,
        AccessDenied = 1u8,
        SystemAudit = 2u8,
        SystemAlarm = 3u8,
        AccessAllowedCompound = 4u8,
        AccessAllowedObject = 5u8,
        AccessDeniedObject = 6u8,
        SystemAuditObject = 7u8,
        SystemAlarmObject = 8u8,
        AccessAllowedCallback = 9u8,
        AccessDeniedCallback = 10u8,
        AccessAllowedCallbackObject = 11u8,
        AccessDeniedCallbackObject = 12u8,
        SystemAuditCallback = 13u8,
        SystemAlarmCallback = 14u8,
        SystemAuditCallbackObject = 15u8,
        MaxDefinedAceType = 16u8,
        ;
        SystemAlarmCallbackObject = MaxDefinedAceType,
    }
}
