use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SynchronisationStageFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SynchronisationStageFlags")]
    enum SynchronisationStageFlags: i32 {
        AllGPUOperations = 7i32,
        ComputeProcessing = 4i32,
        PixelProcessing = 2i32,
        VertexProcessing = 1i32,
    }
}
