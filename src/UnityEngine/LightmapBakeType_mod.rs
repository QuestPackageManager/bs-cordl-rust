use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LightmapBakeType")]
cordl_type! {
    #[il2cpp("UnityEngine", "LightmapBakeType")]
    enum LightmapBakeType: i32 {
        Baked = 2i32,
        Mixed = 1i32,
        Realtime = 4i32,
    }
}
