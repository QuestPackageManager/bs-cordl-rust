use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+InvokePolicy")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "InvokePolicy")]
    enum InvokePolicy: i32 {
        Default = 0i32,
        IncludeDisabled = 1i32,
        Once = 2i32,
    }
}
