use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+OpenFlags")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "OpenFlags")]
    enum OpenFlags: i32 {
        IncludeArchived = 8i32,
        MaxAllowed = 2i32,
        OpenExistingOnly = 4i32,
        ReadOnly = 0i32,
        ReadWrite = 1i32,
    }
}
