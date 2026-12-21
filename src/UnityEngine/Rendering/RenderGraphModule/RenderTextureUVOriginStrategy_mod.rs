use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderTextureUVOriginStrategy"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderTextureUVOriginStrategy")]
    enum RenderTextureUVOriginStrategy: i32 {
        BottomLeft = 0i32,
        PropagateAttachmentOrientation = 1i32,
    }
}
