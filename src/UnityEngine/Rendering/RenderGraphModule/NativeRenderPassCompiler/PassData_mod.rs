use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+PassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.NativeRenderPassCompiler", "PassData", feature = "UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+PassData")]
    struct PassData {
        fields {
            pub passId: i32,
            pub _cordl_type: crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPassType,
            pub hasFoveatedRasterization: bool,
            pub extendedFeatureFlags: crate::UnityEngine::Rendering::RenderGraphModule::ExtendedFeatureFlags,
            pub tag: i32,
            pub shadingRateFragmentSize: crate::UnityEngine::Rendering::ShadingRateFragmentSize,
            pub primitiveShadingRateCombiner: crate::UnityEngine::Rendering::ShadingRateCombiner,
            pub fragmentShadingRateCombiner: crate::UnityEngine::Rendering::ShadingRateCombiner,
            pub mergeState: crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassMergeState,
            pub nativePassIndex: i32,
            pub nativeSubPassIndex: i32,
            pub firstInput: i32,
            pub numInputs: i32,
            pub firstOutput: i32,
            pub numOutputs: i32,
            pub firstFragment: i32,
            pub numFragments: i32,
            pub firstFragmentInput: i32,
            pub numFragmentInputs: i32,
            pub firstSampledOnlyRaster: i32,
            pub numSampledOnlyRaster: i32,
            pub firstRandomAccessResource: i32,
            pub numRandomAccessResources: i32,
            pub firstCreate: i32,
            pub numCreated: i32,
            pub firstDestroy: i32,
            pub numDestroyed: i32,
            pub shadingRateImageIndex: i32,
            pub fragmentInfoWidth: i32,
            pub fragmentInfoHeight: i32,
            pub fragmentInfoVolumeDepth: i32,
            pub fragmentInfoSamples: i32,
            pub waitOnGraphicsFencePassId: i32,
            pub awaitingMyGraphicsFencePassId: i32,
            pub asyncCompute: bool,
            pub hasSideEffects: bool,
            pub culled: bool,
            pub beginNativeSubpass: bool,
            pub fragmentInfoValid: bool,
            pub fragmentInfoHasDepth: bool,
            pub insertGraphicsFence: bool,
            pub hasShadingRateStates: bool,
        }
        methods {
            inst fn AddFirstUse(h: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>, ctx: __il::Gc<__il::Il2CppObject>);
            inst fn AddLastUse(h: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>, ctx: __il::Gc<__il::Il2CppObject>);
            inst fn AddRandomAccessResource();
            inst fn DisconnectFromResources(ctx: __il::Gc<__il::Il2CppObject>, unusedVersionedResourceIdCullingStack: __il::Gc<crate::System::Collections::Generic::Stack_1<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>>, _cordl_type: i32);
            inst fn FirstUsedResources(ctx: __il::Gc<__il::Il2CppObject>) -> crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>;
            inst fn FragmentInputs(ctx: __il::Gc<__il::Il2CppObject>) -> crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassFragmentData>;
            inst fn Fragments(ctx: __il::Gc<__il::Il2CppObject>) -> crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassFragmentData>;
            inst fn GetName(ctx: __il::Gc<__il::Il2CppObject>) -> crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::Name;
            inst fn Inputs(ctx: __il::Gc<__il::Il2CppObject>) -> crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassInputData>;
            inst fn IsUsedAsFragment(h: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>, ctx: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn LastUsedResources(ctx: __il::Gc<__il::Il2CppObject>) -> crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>;
            inst fn Outputs(ctx: __il::Gc<__il::Il2CppObject>) -> crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassOutputData>;
            inst fn RandomWriteTextures(ctx: __il::Gc<__il::Il2CppObject>) -> crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassRandomWriteData>;
            inst fn ResetAndInitialize(pass: __il::ByRef<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>>, passIndex: i32);
            inst fn SampledTexturesIfRaster(ctx: __il::Gc<__il::Il2CppObject>) -> crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>;
            inst fn ShadingRateImage(ctx: __il::Gc<__il::Il2CppObject>) -> crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassFragmentData;
            inst fn TryAddFragment(h: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>, ctx: __il::Gc<__il::Il2CppObject>, errorMessage: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            inst fn TryAddFragmentInput(h: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>, ctx: __il::Gc<__il::Il2CppObject>, errorMessage: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            inst fn TrySetupAndValidateFragmentInfo(h: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>, ctx: __il::Gc<__il::Il2CppObject>, errorMessage: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn _ctor(pass: __il::ByRef<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>>, passIndex: i32) = ".ctor";
            inst fn get_fragmentInfoHasShadingRateImage() -> bool;
        }
    }
}
