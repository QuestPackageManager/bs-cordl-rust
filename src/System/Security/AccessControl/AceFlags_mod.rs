use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+AceFlags")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "AceFlags")]
    enum AceFlags: u8 {
        AuditFlags = 192u8,
        ContainerInherit = 2u8,
        FailedAccess = 128u8,
        InheritOnly = 8u8,
        InheritanceFlags = 15u8,
        Inherited = 16u8,
        NoPropagateInherit = 4u8,
        None = 0u8,
        ObjectInherit = 1u8,
        SuccessfulAccess = 64u8,
    }
}
