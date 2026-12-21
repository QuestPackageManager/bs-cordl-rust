use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BindingStatus")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BindingStatus")]
    enum BindingStatus: i32 {
        Failure = 1i32,
        Pending = 2i32,
        Success = 0i32,
    }
}
