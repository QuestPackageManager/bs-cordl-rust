use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+CallbackOptions")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "CallbackOptions")]
    enum CallbackOptions: i32 {
        Default = 0i32,
        IncludeDisabled = 2i32,
        Once = 4i32,
        Removable = 8i32,
        TrickleDown = 1i32,
    }
}
