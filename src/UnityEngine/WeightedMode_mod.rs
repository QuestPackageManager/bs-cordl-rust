use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+WeightedMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "WeightedMode")]
    enum WeightedMode: i32 {
        Both = 3i32,
        In = 1i32,
        None = 0i32,
        Out = 2i32,
    }
}
