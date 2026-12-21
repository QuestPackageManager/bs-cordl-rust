use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+LoadAudit"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.NativeRenderPassCompiler", "LoadAudit", feature = "UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+LoadAudit")]
    struct LoadAudit {
        fields {
            pub reason: crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::LoadReason,
            pub passId: i32,
        }
        methods {
            inst fn _ctor(setReason: crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::LoadReason, setPassId: i32) = ".ctor";
        }
    }
}
