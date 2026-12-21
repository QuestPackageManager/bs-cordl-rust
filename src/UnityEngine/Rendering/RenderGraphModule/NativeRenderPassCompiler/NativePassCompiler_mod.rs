use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+NativePassCompiler"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.NativeRenderPassCompiler", "NativePassCompiler", feature = "UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+NativePassCompiler")]
    class NativePassCompiler: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub graph: crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::NativePassCompiler_RenderGraphInputInfo,
            pub contextData: __il::Gc<__il::Il2CppObject>,
            pub defaultContextData: __il::Gc<__il::Il2CppObject>,
            pub previousCommandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
            pub m_HasSideEffectPassIdCullingStack: __il::Gc<crate::System::Collections::Generic::Stack_1<i32>>,
            pub m_UnusedVersionedResourceIdCullingStacks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Collections::Generic::Stack_1<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>>>>,
            pub m_DelayedLastUseListPerPassMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>>>>,
            pub m_CompilationCache: __il::Gc<crate::GlobalNamespace::RenderGraphCompilationCache>,
            pub m_TempMRTArrays: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderTargetIdentifier>>>>,
            pub m_BeginRenderPassAttachments: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::AttachmentDescriptor>,
            pub graphPassNamesForDebug: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::Name>>,
        }
        consts {
            ArbitraryMaxNbMergedPasses: i32 = 16i32;
            k_EstimatedPassCount: i32 = 100i32;
            k_MaxSubpass: i32 = 8i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+NativePassCompiler+NativeCompilerProfileId")]
            pub NativeCompilerProfileId = crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::NativePassCompiler_NativeCompilerProfileId;
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+NativePassCompiler+RenderGraphInputInfo")]
            pub RenderGraphInputInfo = crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::NativePassCompiler_RenderGraphInputInfo;
        }
        methods {
            inst fn AddDelayedLastUseToPass(releaseResource: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>, passId: i32);
            inst fn AddLastUseFromDelayedList(passData: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassData>);
            inst fn BuildGraph();
            inst fn Cleanup();
            inst fn Clear(clearContextData: bool);
            inst fn ClearDelayedLastUseListAtPass(passId: i32);
            inst fn Compile(resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>);
            inst fn CullRenderGraphPassesWritingOnlyUnusedResources();
            inst fn CullUnusedRenderGraphPasses();
            inst fn DetectMemoryLessResources();
            inst fn DetermineLoadStoreActions(nativePass: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::NativePassData>);
            inst fn Dispose();
            inst fn EndRenderGraphPass(rgContext: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>>, passData: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassData>, inRenderPass: __il::ByRefMut<bool>, resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>, nrpBegan: bool);
            inst fn ExecuteBeginRenderPass(rgContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>, resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>, nativePass: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::NativePassData>);
            inst fn ExecuteDestroyResource(rgContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>, resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>, pass: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassData>);
            inst fn ExecuteGraph(rgContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>, resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>, passes: __il::ByRef<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>>>>);
            inst fn ExecuteInitializeResource(rgContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>, resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>, pass: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassData>) -> bool;
            inst fn ExecuteRenderGraphPass(rgContext: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>>, resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>, pass: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>);
            inst fn ExecuteSetRandomWriteTarget(cmd: __il::ByRef<__il::Gc<crate::UnityEngine::Rendering::CommandBuffer>>, resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>, index: i32, resource: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>, preserveCounterValue: bool);
            inst fn ExecuteSetRenderTargets(pass: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>, rgContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>);
            virtual(1) fn Finalize();
            inst fn FindFirstNonCulledPassIdGoingBackward(startPassId: i32, startPassIsIncluded: bool) -> i32;
            inst fn FindFirstPassIdOnGraphicsQueueAwaitingFenceGoingForward(startAsyncPass: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassData>, firstPassIdAwaiting: __il::ByRefMut<i32>) -> bool;
            inst fn FindResourceUsageRangeAndSynchronization();
            inst fn GenerateNativeCompilerDebugData(debugData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData>>);
            inst fn HandleExtendedFeatureFlags();
            inst fn Initialize(resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>, renderPasses: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>>>, debugParams: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphDebugParams>, debugName: __il::Gc<__il::Il2CppString>, useCompilationCaching: bool, graphHash: i32, frameIndex: i32, renderTextureUVOriginStrategy: crate::UnityEngine::Rendering::RenderGraphModule::RenderTextureUVOriginStrategy) -> bool;
            static fn InjectSpaces(camelCaseString: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn IsGlobalTextureInPass(pass: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>, handle: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle>) -> bool;
            static fn IsSameNativeSubPass(a: __il::ByRefMut<crate::UnityEngine::Rendering::SubPassDescriptor>, b: __il::ByRefMut<crate::UnityEngine::Rendering::SubPassDescriptor>) -> bool;
            static fn MakeAttachmentInfo(ctx: __il::Gc<__il::Il2CppObject>, nativePass: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::NativePassData>, attachmentIndex: i32) -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData_PassData_NRPInfo_NativeRenderPassInfo_AttachmentInfo>;
            static fn MakePassBreakInfoMessage(ctx: __il::Gc<__il::Il2CppObject>, nativePass: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::NativePassData>) -> __il::Gc<__il::Il2CppString>;
            static fn MakePassMergeMessage(ctx: __il::Gc<__il::Il2CppObject>, pass: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassData>, prevPass: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassData>, mergeResult: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassBreakAudit>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New(cache: __il::Gc<crate::GlobalNamespace::RenderGraphCompilationCache>);
            inst fn PrepareNativeRenderPasses();
            inst fn PropagateTextureUVOrigin();
            inst fn SetPassStatesForNativePass(nativePassId: i32);
            inst fn SetupContextData(resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>);
            inst fn TryMergeNativePasses();
            inst fn TrySetupRasterFragmentList(ctxPass: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassData>, inputPass: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>>, errorMessage: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn ValidateAttachment(attRenderTargetInfo: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RenderTargetInfo>, resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>, nativePassWidth: i32, nativePassHeight: i32, nativePassMSAASamples: i32, isVrs: bool, isShaderResolve: bool);
            inst fn ValidateNativePass(nativePass: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::NativePassData>, width: i32, height: i32, depth: i32, samples: i32, attachmentCount: i32);
            inst fn ValidatePasses();
            inst fn _ctor(cache: __il::Gc<crate::GlobalNamespace::RenderGraphCompilationCache>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+NativePassCompiler+NativeCompilerProfileId"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.NativeRenderPassCompiler", "NativePassCompiler/NativeCompilerProfileId")]
    enum NativePassCompiler_NativeCompilerProfileId: i32 {
        NRPRGComp_BuildGraph = 2i32,
        NRPRGComp_CullNodes = 3i32,
        NRPRGComp_DetectMemorylessResources = 6i32,
        NRPRGComp_ExecuteBeginRenderpassCommand = 9i32,
        NRPRGComp_ExecuteDestroyResources = 10i32,
        NRPRGComp_ExecuteInitializeResources = 8i32,
        NRPRGComp_FindResourceUsageRanges = 5i32,
        NRPRGComp_PrepareNativePass = 0i32,
        NRPRGComp_PropagateTextureUVOrigin = 7i32,
        NRPRGComp_SetupContextData = 1i32,
        NRPRGComp_TryMergeNativePasses = 4i32,
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+NativePassCompiler+RenderGraphInputInfo"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule.NativeRenderPassCompiler", "NativePassCompiler/RenderGraphInputInfo", feature = "UnityEngine+Rendering+RenderGraphModule+NativeRenderPassCompiler+NativePassCompiler+RenderGraphInputInfo")]
    struct NativePassCompiler_RenderGraphInputInfo {
        fields {
            pub m_ResourcesForDebugOnly: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>,
            pub m_RenderPasses: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>>>,
            pub debugName: __il::Gc<__il::Il2CppString>,
            pub disablePassCulling: bool,
            pub disablePassMerging: bool,
            pub renderTextureUVOriginStrategy: crate::UnityEngine::Rendering::RenderGraphModule::RenderTextureUVOriginStrategy,
        }
    }
}
