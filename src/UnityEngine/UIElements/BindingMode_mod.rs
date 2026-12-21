use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BindingMode")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BindingMode")]
    enum BindingMode: i32 {
        ToSource = 1i32,
        ToTarget = 2i32,
        ToTargetOnce = 3i32,
        TwoWay = 0i32,
    }
}
