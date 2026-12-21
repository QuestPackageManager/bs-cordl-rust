use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+PassType")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "PassType")]
    enum PassType: i32 {
        Deferred = 10i32,
        ForwardAdd = 5i32,
        ForwardBase = 4i32,
        GrabPass = 15i32,
        LightPrePassBase = 6i32,
        LightPrePassFinal = 7i32,
        Meta = 11i32,
        MotionVectors = 12i32,
        Normal = 0i32,
        ScriptableRenderPipeline = 13i32,
        ScriptableRenderPipelineDefaultUnlit = 14i32,
        ShadowCaster = 8i32,
        Vertex = 1i32,
        VertexLM = 2i32,
        VertexLMRGBM = 3i32,
    }
}
