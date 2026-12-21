use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+NativePassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.NativeRenderPassCompiler", "NativePassData", feature = "UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+NativePassData")]
    struct NativePassData {
        fields {
            pub loadAudit: crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::FixedAttachmentArray_1<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::LoadAudit>,
            pub storeAudit: crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::FixedAttachmentArray_1<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::StoreAudit>,
            pub breakAudit: crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassBreakAudit,
            pub fragments: crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::FixedAttachmentArray_1<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassFragmentData>,
            pub attachments: crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::FixedAttachmentArray_1<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::NativePassAttachment>,
            pub firstGraphPass: i32,
            pub lastGraphPass: i32,
            pub numGraphPasses: i32,
            pub firstNativeSubPass: i32,
            pub numNativeSubPasses: i32,
            pub width: i32,
            pub height: i32,
            pub volumeDepth: i32,
            pub samples: i32,
            pub hasDepth: bool,
            pub hasFoveatedRasterization: bool,
        }
        methods {
            static fn CanMerge(contextData: __il::Gc<__il::Il2CppObject>, activeNativePassId: i32, passIdToMerge: i32) -> crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassBreakAudit;
            static fn CanMergeNativeSubPass(contextData: __il::Gc<__il::Il2CppObject>, nativePass: crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::NativePassData, passToMerge: crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassData) -> bool;
            inst fn Clear();
            inst fn GetGraphPassNames(ctx: __il::Gc<__il::Il2CppObject>, dest: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::Name>>);
            inst fn GraphPasses(ctx: __il::Gc<__il::Il2CppObject>) -> crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassData>;
            inst fn IsValid() -> bool;
            static fn SetPassStatesForNativePass(contextData: __il::Gc<__il::Il2CppObject>, nativePassId: i32);
            static fn TryMerge(contextData: __il::Gc<__il::Il2CppObject>, activeNativePassId: i32, passIdToMerge: i32) -> crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassBreakAudit;
            static fn TryMergeNativeSubPass(contextData: __il::Gc<__il::Il2CppObject>, nativePass: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::NativePassData>, passToMerge: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassData>);
            static fn UpdateNativeSubPassesAttachments(contextData: __il::Gc<__il::Il2CppObject>, nativePass: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::NativePassData>);
            inst fn _ctor(pass: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassData>, ctx: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
