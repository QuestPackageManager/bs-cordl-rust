use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Playables+PlayState")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "PlayState")]
    enum PlayState: i32 {
        Delayed = 2i32,
        Paused = 0i32,
        Playing = 1i32,
    }
}
