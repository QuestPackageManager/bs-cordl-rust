use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+PlayMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "PlayMode")]
    enum PlayMode: i32 {
        StopAll = 4i32,
        StopSameLayer = 0i32,
    }
}
