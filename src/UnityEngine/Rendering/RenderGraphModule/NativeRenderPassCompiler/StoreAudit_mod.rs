use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+StoreAudit"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.NativeRenderPassCompiler", "StoreAudit", feature = "UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+StoreAudit")]
    struct StoreAudit {
        fields {
            pub reason: crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::StoreReason,
            pub passId: i32,
            pub msaaReason: crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::StoreReason,
            pub msaaPassId: i32,
        }
        methods {
            inst fn _ctor(setReason: crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::StoreReason, setPassId: i32, setMsaaReason: crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::StoreReason, setMsaaPassId: i32) = ".ctor";
        }
    }
}
