use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LineTextureMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "LineTextureMode")]
    enum LineTextureMode: i32 {
        DistributePerSegment = 2i32,
        RepeatPerSegment = 3i32,
        Static = 4i32,
        Stretch = 0i32,
        Tile = 1i32,
    }
}
