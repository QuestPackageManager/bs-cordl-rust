use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Principal+TokenImpersonationLevel")]
cordl_type! {
    #[il2cpp("System.Security.Principal", "TokenImpersonationLevel")]
    enum TokenImpersonationLevel: i32 {
        Anonymous = 1i32,
        Delegation = 4i32,
        Identification = 2i32,
        Impersonation = 3i32,
        None = 0i32,
    }
}
