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
            pub shadingRateImageIndex: i32,
            pub hasDepth: bool,
            pub hasFoveatedRasterization: bool,
            pub hasShadingRateStates: bool,
            pub extendedFeatureFlags: crate::UnityEngine::Rendering::RenderGraphModule::ExtendedFeatureFlags,
            pub shadingRateFragmentSize: crate::UnityEngine::Rendering::ShadingRateFragmentSize,
            pub primitiveShadingRateCombiner: crate::UnityEngine::Rendering::ShadingRateCombiner,
            pub fragmentShadingRateCombiner: crate::UnityEngine::Rendering::ShadingRateCombiner,
        }
        methods {
            inst fn AddDepthAttachmentFirstDuringMerge(contextData: __il::Gc<__il::Il2CppObject>, depthAttachment: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassFragmentData>);
            static fn AreExtendedFeatureFlagsCompatible(flags0: crate::UnityEngine::Rendering::RenderGraphModule::ExtendedFeatureFlags, flags1: crate::UnityEngine::Rendering::RenderGraphModule::ExtendedFeatureFlags) -> bool;
            static fn CanMerge(contextData: __il::Gc<__il::Il2CppObject>, activeNativePassId: i32, passIdToMerge: i32) -> crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassBreakAudit;
            static fn CanMergeMSAASamples(nativePass: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::NativePassData>, passToMerge: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassData>) -> bool;
            static fn CanMergeNativeSubPass(contextData: __il::Gc<__il::Il2CppObject>, nativePass: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::NativePassData>, passToMerge: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassData>) -> bool;
            inst fn Clear();
            inst fn GetGraphPassNames(ctx: __il::Gc<__il::Il2CppObject>, dest: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::Name>>);
            inst fn GetSubPassFlagForMerging() -> crate::UnityEngine::Rendering::SubPassFlags;
            inst fn GraphPasses(ctx: __il::Gc<__il::Il2CppObject>, actualPasses: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassData>>) -> crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassData>;
            inst fn IsValid() -> bool;
            static fn SetPassStatesForNativePass(contextData: __il::Gc<__il::Il2CppObject>, nativePassId: i32);
            static fn TotalAttachmentsSizeExceedPixelStorageLimit(contextData: __il::Gc<__il::Il2CppObject>, nativePass: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::NativePassData>, attachmentsToTryAdding: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::FixedAttachmentArray_1<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassFragmentData>>) -> bool;
            static fn TryMerge(contextData: __il::Gc<__il::Il2CppObject>, activeNativePassId: i32, passIdToMerge: i32) -> crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassBreakAudit;
            static fn TryMergeNativeSubPass(contextData: __il::Gc<__il::Il2CppObject>, nativePass: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::NativePassData>, passToMerge: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassData>);
            inst fn _ctor(pass: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassData>, ctx: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_hasShadingRateImage() -> bool;
        }
    }
}
