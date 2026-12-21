use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LightmapsMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "LightmapsMode")]
    enum LightmapsMode: i32 {
        CombinedDirectional = 1i32,
        NonDirectional = 0i32,
    }
}
