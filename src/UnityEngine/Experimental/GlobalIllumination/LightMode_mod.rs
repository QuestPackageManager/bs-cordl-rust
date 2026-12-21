use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+GlobalIllumination+LightMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.GlobalIllumination", "LightMode")]
    enum LightMode: u8 {
        Baked = 2u8,
        Mixed = 1u8,
        Realtime = 0u8,
        Unknown = 3u8,
    }
}
