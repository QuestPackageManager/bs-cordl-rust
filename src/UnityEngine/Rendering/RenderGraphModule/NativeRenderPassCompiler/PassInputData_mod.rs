use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+PassInputData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.NativeRenderPassCompiler", "PassInputData", feature = "UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+PassInputData")]
    struct PassInputData {
        fields {
            pub resource: crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle,
        }
        methods {
            inst fn _ctor(resource: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>) = ".ctor";
        }
    }
}
