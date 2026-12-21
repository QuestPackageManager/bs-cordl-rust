use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+PassOutputData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.NativeRenderPassCompiler", "PassOutputData", feature = "UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+PassOutputData")]
    struct PassOutputData {
        fields {
            pub resource: crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle,
        }
        methods {
            inst fn _ctor(resource: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>) = ".ctor";
        }
    }
}
