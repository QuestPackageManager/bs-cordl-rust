use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+DepthAccess")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "DepthAccess")]
    enum DepthAccess: i32 {
        Read = 1i32,
        ReadWrite = 3i32,
        Write = 2i32,
    }
}
