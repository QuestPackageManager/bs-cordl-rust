use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Security+AuthenticationLevel")]
cordl_type! {
    #[il2cpp("System.Net.Security", "AuthenticationLevel")]
    enum AuthenticationLevel: i32 {
        MutualAuthRequested = 1i32,
        MutualAuthRequired = 2i32,
        None = 0i32,
    }
}
