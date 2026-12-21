use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RTClearFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RTClearFlags")]
    enum RTClearFlags: i32 {
        All = 7i32,
        Color = 1i32,
        ColorDepth = 3i32,
        ColorStencil = 5i32,
        Depth = 2i32,
        DepthStencil = 6i32,
        None = 0i32,
        Stencil = 4i32,
    }
}
