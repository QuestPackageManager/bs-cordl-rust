use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+AuditFlags")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "AuditFlags")]
    enum AuditFlags: i32 {
        Failure = 2i32,
        None = 0i32,
        Success = 1i32,
    }
}
