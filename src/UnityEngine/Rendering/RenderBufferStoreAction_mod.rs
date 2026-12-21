use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderBufferStoreAction")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderBufferStoreAction")]
    enum RenderBufferStoreAction: i32 {
        DontCare = 3i32,
        Resolve = 1i32,
        Store = 0i32,
        StoreAndResolve = 2i32,
    }
}
