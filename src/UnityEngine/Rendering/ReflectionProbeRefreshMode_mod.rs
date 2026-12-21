use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ReflectionProbeRefreshMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ReflectionProbeRefreshMode")]
    enum ReflectionProbeRefreshMode: i32 {
        EveryFrame = 1i32,
        OnAwake = 0i32,
        ViaScripting = 2i32,
    }
}
