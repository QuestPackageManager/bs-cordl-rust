use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+QueueMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "QueueMode")]
    enum QueueMode: i32 {
        CompleteOthers = 0i32,
        PlayNow = 2i32,
    }
}
