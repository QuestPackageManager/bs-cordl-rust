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
            pub toVisitPassIds: __il::Gc<crate::System::Collections::Generic::Stack_1<i32>>,
            pub m_CompilationCache: __il::Gc<crate::GlobalNamespace::RenderGraphCompilationCache>,
            pub m_BeginRenderPassAttachments: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::AttachmentDescriptor>,
            pub m_Disposed: bool,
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
            inst fn BuildGraph();
            inst fn Cleanup();
            inst fn Clear(clearContextData: bool);
            inst fn Compile(resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>);
            inst fn CullUnusedRenderPasses();
            inst fn DetectMemoryLessResources();
            inst fn DetermineLoadStoreActions(nativePass: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::NativePassData>);
            inst fn Dispose();
            inst fn ExecuteBeginRenderPass(rgContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>, resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>, nativePass: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::NativePassData>);
            inst fn ExecuteCreateRessource(rgContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>, resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>, pass: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassData>);
            inst fn ExecuteDestroyResource(rgContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>, resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>, pass: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassData>);
            inst fn ExecuteGraph(rgContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>, resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>, passes: __il::ByRef<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>>>>);
            inst fn ExecuteGraphNode(rgContext: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>>, resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>, pass: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>);
            virtual(1) fn Finalize();
            inst fn FindResourceUsageRanges();
            inst fn GenerateNativeCompilerDebugData(debugData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData>>);
            inst fn Initialize(resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>, renderPasses: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>>>, disableCulling: bool, debugName: __il::Gc<__il::Il2CppString>, useCompilationCaching: bool, graphHash: i32, frameIndex: i32) -> bool;
            static fn InjectSpaces(camelCaseString: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn IsGlobalTextureInPass(pass: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>, handle: crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle) -> bool;
            static fn IsSameNativeSubPass(a: __il::ByRefMut<crate::UnityEngine::Rendering::SubPassDescriptor>, b: __il::ByRefMut<crate::UnityEngine::Rendering::SubPassDescriptor>) -> bool;
            static fn MakeAttachmentInfo(ctx: __il::Gc<__il::Il2CppObject>, nativePass: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::NativePassData>, attachmentIndex: i32) -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData_PassData_NRPInfo_NativeRenderPassInfo_AttachmentInfo>;
            static fn MakePassBreakInfoMessage(ctx: __il::Gc<__il::Il2CppObject>, nativePass: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::NativePassData>) -> __il::Gc<__il::Il2CppString>;
            static fn MakePassMergeMessage(ctx: __il::Gc<__il::Il2CppObject>, pass: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassData>, prevPass: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassData>, mergeResult: crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::PassBreakAudit) -> __il::Gc<__il::Il2CppString>;
            ctor fn New(cache: __il::Gc<crate::GlobalNamespace::RenderGraphCompilationCache>);
            inst fn PrepareNativeRenderPasses();
            inst fn SetPassStatesForNativePass(nativePassId: i32);
            inst fn SetRandomWriteTarget(cmd: __il::ByRef<__il::Gc<crate::UnityEngine::Rendering::CommandBuffer>>, resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>, index: i32, resource: crate::UnityEngine::Rendering::RenderGraphModule::ResourceHandle, preserveCounterValue: bool);
            inst fn SetupContextData(resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>);
            inst fn TryMergeNativePasses();
            inst fn ValidateAttachmentRenderTarget(attRenderTargetInfo: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RenderTargetInfo>, resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>, nativePassWidth: i32, nativePassHeight: i32, nativePassMSAASamples: i32);
            inst fn ValidateNativePass(nativePass: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::NativePassData>, width: i32, height: i32, depth: i32, samples: i32, attachmentCount: i32);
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
        NRPRGComp_ExecuteBeginRenderpassCommand = 8i32,
        NRPRGComp_ExecuteCreateResources = 7i32,
        NRPRGComp_ExecuteDestroyResources = 9i32,
        NRPRGComp_FindResourceUsageRanges = 5i32,
        NRPRGComp_PrepareNativePass = 0i32,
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
            pub disableCulling: bool,
        }
    }
}
