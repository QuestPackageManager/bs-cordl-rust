use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderersBatchersContextDesc")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderersBatchersContextDesc", feature = "UnityEngine+Rendering+RenderersBatchersContextDesc")]
    struct RenderersBatchersContextDesc {
        fields {
            pub instanceNumInfo: crate::UnityEngine::Rendering::InstanceNumInfo,
            pub supportDitheringCrossFade: bool,
            pub enableBoundingSpheresInstanceData: bool,
            pub smallMeshScreenPercentage: f32,
            pub enableCullerDebugStats: bool,
        }
        methods {
            static fn NewDefault() -> crate::UnityEngine::Rendering::RenderersBatchersContextDesc;
        }
    }
}
