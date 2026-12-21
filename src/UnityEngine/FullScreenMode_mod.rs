use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+FullScreenMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "FullScreenMode")]
    enum FullScreenMode: i32 {
        ExclusiveFullScreen = 0i32,
        FullScreenWindow = 1i32,
        MaximizedWindow = 2i32,
        Windowed = 3i32,
    }
}
