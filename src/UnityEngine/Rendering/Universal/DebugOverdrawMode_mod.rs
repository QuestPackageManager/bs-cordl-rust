use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DebugOverdrawMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugOverdrawMode")]
    enum DebugOverdrawMode: i32 {
        All = 3i32,
        None = 0i32,
        Opaque = 1i32,
        Transparent = 2i32,
    }
}
