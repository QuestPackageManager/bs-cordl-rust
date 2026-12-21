use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SynchronisationStage")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SynchronisationStage")]
    enum SynchronisationStage: i32 {
        PixelProcessing = 1i32,
        VertexProcessing = 0i32,
    }
}
