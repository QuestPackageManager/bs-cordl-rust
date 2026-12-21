use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngineInternal+LightmapType")]
cordl_type! {
    #[il2cpp("UnityEngineInternal", "LightmapType")]
    enum LightmapType: i32 {
        DynamicLightmap = 1i32,
        NoLightmap = -1i32,
        StaticLightmap = 0i32,
    }
}
