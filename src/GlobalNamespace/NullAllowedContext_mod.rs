use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NullAllowedContext")]
cordl_type! {
    #[il2cpp("", "NullAllowedContext")]
    enum NullAllowedContext: i32 {
        Everywhere = 0i32,
        Prefab = 1i32,
    }
}
