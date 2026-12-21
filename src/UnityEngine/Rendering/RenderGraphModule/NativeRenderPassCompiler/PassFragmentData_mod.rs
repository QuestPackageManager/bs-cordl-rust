use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+PassFragmentData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.NativeRenderPassCompiler", "PassFragmentData", feature = "UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+PassFragmentData")]
    struct PassFragmentData {
        fields {
            pub resource: crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle,
            pub accessFlags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags,
            pub mipLevel: i32,
            pub depthSlice: i32,
        }
        methods {
            virtual(2) fn GetHashCode() -> i32;
            static fn SameSubResource(x: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassFragmentData>, y: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassFragmentData>) -> bool;
            inst fn _ctor(handle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>, flags: crate::UnityEngine::Rendering::RenderGraphModule::AccessFlags, mipLevel: i32, depthSlice: i32) = ".ctor";
        }
    }
}
