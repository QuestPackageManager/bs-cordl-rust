use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Lifetime+LeaseState")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Lifetime", "LeaseState")]
    enum LeaseState: i32 {
        Active = 2i32,
        Expired = 4i32,
        Initial = 1i32,
        Null = 0i32,
        Renewing = 3i32,
    }
}
