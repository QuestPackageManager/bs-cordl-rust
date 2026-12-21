use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ThreadPriority")]
cordl_type! {
    #[il2cpp("UnityEngine", "ThreadPriority")]
    enum ThreadPriority: i32 {
        BelowNormal = 1i32,
        High = 4i32,
        Low = 0i32,
        Normal = 2i32,
    }
}
