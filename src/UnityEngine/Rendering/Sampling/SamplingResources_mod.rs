use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Sampling+SamplingResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Sampling", "SamplingResources", feature = "UnityEngine+Rendering+Sampling+SamplingResources")]
    class SamplingResources: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_SobolScramblingTile: __il::Gc<crate::UnityEngine::Texture2D>,
            pub m_SobolRankingTile: __il::Gc<crate::UnityEngine::Texture2D>,
            pub m_SobolOwenScrambled256Samples: __il::Gc<crate::UnityEngine::Texture2D>,
            pub m_SobolBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Sampling+SamplingResources+ResourceType")]
            pub ResourceType = crate::UnityEngine::Rendering::Sampling::SamplingResources_ResourceType;
        }
        methods {
            static fn Bind(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, resources: __il::Gc<crate::UnityEngine::Rendering::Sampling::SamplingResources>);
            inst fn Dispose();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Sampling+SamplingResources+ResourceType")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Sampling", "SamplingResources/ResourceType")]
    enum SamplingResources_ResourceType: i32 {
        All = 3i32,
        BlueNoiseTextures = 1i32,
        SobolMatrices = 2i32,
    }
}
