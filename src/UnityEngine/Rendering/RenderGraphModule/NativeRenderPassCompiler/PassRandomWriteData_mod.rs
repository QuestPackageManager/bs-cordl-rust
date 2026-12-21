use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+PassRandomWriteData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.NativeRenderPassCompiler", "PassRandomWriteData", feature = "UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+PassRandomWriteData")]
    struct PassRandomWriteData {
        fields {
            pub resource: crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle,
            pub index: i32,
            pub preserveCounterValue: bool,
        }
        methods {
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(resource: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>, index: i32, preserveCounterValue: bool) = ".ctor";
        }
    }
}
