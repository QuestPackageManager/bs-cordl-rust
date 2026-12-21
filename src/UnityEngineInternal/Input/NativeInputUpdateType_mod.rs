use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngineInternal+Input+NativeInputUpdateType")]
cordl_type! {
    #[il2cpp("UnityEngineInternal.Input", "NativeInputUpdateType")]
    enum NativeInputUpdateType: i32 {
        BeforeRender = 4i32,
        Dynamic = 1i32,
        Editor = 8i32,
        Fixed = 2i32,
        IgnoreFocus = -2147483648i32,
    }
}
