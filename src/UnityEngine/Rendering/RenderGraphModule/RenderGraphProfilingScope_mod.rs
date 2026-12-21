use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraphProfilingScope")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraphProfilingScope", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphProfilingScope")]
    struct RenderGraphProfilingScope, default = zeroed {
        implements {
            crate::System::IDisposable,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn _ctor(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, sampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>) = ".ctor";
        }
    }
}
