use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+PassBreakAudit"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.NativeRenderPassCompiler", "PassBreakAudit", feature = "UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+PassBreakAudit")]
    struct PassBreakAudit {
        fields {
            pub reason: crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassBreakReason,
            pub breakPass: i32,
        }
        methods {
            inst fn _ctor(reason: crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassBreakReason, breakPass: i32) = ".ctor";
        }
    }
}
