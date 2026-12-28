use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+DispatchMode")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "DispatchMode")]
    enum DispatchMode: i32 {
        Default = 1i32,
        Immediate = 2i32,
        ;
        Queued = Default,
    }
}
