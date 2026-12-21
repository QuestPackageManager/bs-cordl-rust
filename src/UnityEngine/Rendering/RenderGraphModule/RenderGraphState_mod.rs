use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraphState")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraphState")]
    enum RenderGraphState: i32 {
        Active = 7i32,
        Executing = 4i32,
        Idle = 0i32,
        RecordingGraph = 1i32,
        RecordingPass = 2i32,
    }
}
