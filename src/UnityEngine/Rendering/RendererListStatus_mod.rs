use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RendererListStatus")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RendererListStatus")]
    enum RendererListStatus: i32 {
        kRendererListEmpty = 0i32,
        kRendererListInvalid = -2i32,
        kRendererListPopulated = 1i32,
        kRendererListProcessing = -1i32,
    }
}
