use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EntitlementStatus")]
cordl_type! {
    #[il2cpp("", "EntitlementStatus")]
    enum EntitlementStatus: i32 {
        Failed = 0i32,
        NotOwned = 2i32,
        Owned = 1i32,
    }
}
