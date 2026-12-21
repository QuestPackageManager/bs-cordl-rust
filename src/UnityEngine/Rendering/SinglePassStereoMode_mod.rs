use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SinglePassStereoMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SinglePassStereoMode")]
    enum SinglePassStereoMode: i32 {
        Instancing = 2i32,
        Multiview = 3i32,
        None = 0i32,
        SideBySide = 1i32,
    }
}
