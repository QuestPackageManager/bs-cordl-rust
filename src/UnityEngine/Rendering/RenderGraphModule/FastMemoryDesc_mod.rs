use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+FastMemoryDesc")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "FastMemoryDesc", feature = "UnityEngine+Rendering+RenderGraphModule+FastMemoryDesc")]
    struct FastMemoryDesc {
        fields {
            pub inFastMemory: bool,
            pub flags: crate::UnityEngine::Rendering::FastMemoryFlags,
            pub residencyFraction: f32,
        }
    }
}
