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
            pub tag: i32,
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
            pub firstRandomAccessResource: i32,
            pub numRandomAccessResources: i32,
            pub firstCreate: i32,
            pub numCreated: i32,
            pub firstDestroy: i32,
            pub numDestroyed: i32,
            pub fragmentInfoWidth: i32,
            pub fragmentInfoHeight: i32,
            pub fragmentInfoVolumeDepth: i32,
            pub fragmentInfoSamples: i32,
            pub waitOnGraphicsFencePassId: i32,
            pub asyncCompute: bool,
            pub hasSideEffects: bool,
            pub culled: bool,
            pub beginNativeSubpass: bool,
            pub fragmentInfoValid: bool,
            pub fragmentInfoHasDepth: bool,
            pub insertGraphicsFence: bool,
        }
        methods {
            inst fn AddFirstUse(h: crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle, ctx: __il::Gc<__il::Il2CppObject>);
            inst fn AddFragment(h: crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle, ctx: __il::Gc<__il::Il2CppObject>);
            inst fn AddFragmentInput(h: crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle, ctx: __il::Gc<__il::Il2CppObject>);
            inst fn AddLastUse(h: crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle, ctx: __il::Gc<__il::Il2CppObject>);
            inst fn AddRandomAccessResource();
            inst fn FirstUsedResources(ctx: __il::Gc<__il::Il2CppObject>) -> crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>;
            inst fn FragmentInputs(ctx: __il::Gc<__il::Il2CppObject>) -> crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassFragmentData>;
            inst fn Fragments(ctx: __il::Gc<__il::Il2CppObject>) -> crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassFragmentData>;
            inst fn GetName(ctx: __il::Gc<__il::Il2CppObject>) -> crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::Name;
            inst fn Inputs(ctx: __il::Gc<__il::Il2CppObject>) -> crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassInputData>;
            inst fn IsUsedAsFragment(h: crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle, ctx: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn LastUsedResources(ctx: __il::Gc<__il::Il2CppObject>) -> crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>;
            inst fn Outputs(ctx: __il::Gc<__il::Il2CppObject>) -> crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassOutputData>;
            inst fn RandomWriteTextures(ctx: __il::Gc<__il::Il2CppObject>) -> crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassRandomWriteData>;
            inst fn ResetAndInitialize(pass: __il::ByRef<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>>, passIndex: i32);
            inst fn SetupAndValidateFragmentInfo(h: crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle, ctx: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(pass: __il::ByRef<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>>, passIndex: i32) = ".ctor";
        }
    }
}
