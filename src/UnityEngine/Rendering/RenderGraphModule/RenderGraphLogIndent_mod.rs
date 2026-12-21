use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraphLogIndent")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraphLogIndent", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphLogIndent")]
    struct RenderGraphLogIndent {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Indentation: i32,
            pub m_Logger: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphLogger>,
            pub m_Disposed: bool,
        }
        methods {
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn _ctor(logger: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphLogger>, indentation: i32) = ".ctor";
        }
    }
}
