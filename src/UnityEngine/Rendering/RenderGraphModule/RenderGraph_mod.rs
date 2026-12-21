use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraph")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraph", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph")]
    class RenderGraph: __il::Il2CppObject {
        fields {
            pub nativeCompiler: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::NativePassCompiler>,
            pub _nativeRenderPassesEnabled_k__BackingField: bool,
            pub m_Resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>,
            pub m_RenderGraphPool: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphObjectPool>,
            pub m_builderInstance: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphBuilders>,
            pub m_RenderPasses: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>>>,
            pub m_RendererLists: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle>>,
            pub m_DebugParameters: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphDebugParams>,
            pub m_FrameInformationLogger: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphLogger>,
            pub m_DefaultResources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphDefaultResources>,
            pub m_DefaultProfilingSamplers: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>>>,
            pub m_RenderGraphContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>,
            pub m_PreviousCommandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
            pub m_ImmediateModeResourceList: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Generic::List_1<i32>>>>,
            pub m_CompilationCache: __il::Gc<crate::GlobalNamespace::RenderGraphCompilationCache>,
            pub m_TempMRTArrays: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderTargetIdentifier>>>>,
            pub m_CullingStack: __il::Gc<crate::System::Collections::Generic::Stack_1<i32>>,
            pub m_CurrentExecutionName: __il::Gc<__il::Il2CppString>,
            pub m_ExecutionCount: i32,
            pub m_CurrentFrameIndex: i32,
            pub m_CurrentImmediatePassIndex: i32,
            pub m_ExecutionExceptionWasRaised: bool,
            pub m_HasRenderGraphBegun: bool,
            pub m_RendererListCulling: bool,
            pub m_EnableCompilationCaching: bool,
            pub m_DefaultCompiledGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledGraph>,
            pub m_CurrentCompiledGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledGraph>,
            pub m_CaptureDebugDataForExecution: __il::Gc<__il::Il2CppString>,
            pub m_DebugData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData>>>,
            pub _name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub registeredGlobals: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>,
            pub k_PassNameDebugIgnoreList: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        consts {
            k_BeginProfilingSamplerPassName: &'static str = "BeginProfile";
            k_EndProfilingSamplerPassName: &'static str = "EndProfile";
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+CompiledGraph")]
            pub CompiledGraph = crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledGraph;
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+CompiledPassInfo")]
            pub CompiledPassInfo = crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledPassInfo;
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+CompiledResourceInfo")]
            pub CompiledResourceInfo = crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledResourceInfo;
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData")]
            pub DebugData = crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData;
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+ICompiledGraph")]
            ICompiledGraph = crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_ICompiledGraph;
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+OnExecutionRegisteredDelegate")]
            pub OnExecutionRegisteredDelegate = crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_OnExecutionRegisteredDelegate;
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+OnGraphRegisteredDelegate")]
            pub OnGraphRegisteredDelegate = crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_OnGraphRegisteredDelegate;
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+ProfilingScopePassData")]
            pub ProfilingScopePassData = crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_ProfilingScopePassData;
        }
        methods {
            inst fn AddComputePass_Il2CppString_i32_0<PassData>(passName: __il::Gc<__il::Il2CppString>, passData: __il::ByRefMut<PassData>, file: __il::Gc<__il::Il2CppString>, line: i32) -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IComputeRenderGraphBuilder> = "AddComputePass";
            inst fn AddComputePass_ProfilingSampler_Il2CppString_i32_1<PassData>(passName: __il::Gc<__il::Il2CppString>, passData: __il::ByRefMut<PassData>, sampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>, file: __il::Gc<__il::Il2CppString>, line: i32) -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IComputeRenderGraphBuilder> = "AddComputePass";
            inst fn AddPassDebugMetadata(renderPass: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>, file: __il::Gc<__il::Il2CppString>, line: i32);
            inst fn AddRasterRenderPass_Il2CppString_i32_0<PassData>(passName: __il::Gc<__il::Il2CppString>, passData: __il::ByRefMut<PassData>, file: __il::Gc<__il::Il2CppString>, line: i32) -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IRasterRenderGraphBuilder> = "AddRasterRenderPass";
            inst fn AddRasterRenderPass_ProfilingSampler_Il2CppString_i32_1<PassData>(passName: __il::Gc<__il::Il2CppString>, passData: __il::ByRefMut<PassData>, sampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>, file: __il::Gc<__il::Il2CppString>, line: i32) -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IRasterRenderGraphBuilder> = "AddRasterRenderPass";
            inst fn AddRenderPass_Il2CppString_i32_1<PassData>(passName: __il::Gc<__il::Il2CppString>, passData: __il::ByRefMut<PassData>, file: __il::Gc<__il::Il2CppString>, line: i32) -> crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphBuilder = "AddRenderPass";
            inst fn AddRenderPass_ProfilingSampler_Il2CppString_i32_0<PassData>(passName: __il::Gc<__il::Il2CppString>, passData: __il::ByRefMut<PassData>, sampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>, file: __il::Gc<__il::Il2CppString>, line: i32) -> crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphBuilder = "AddRenderPass";
            inst fn AddUnsafePass_Il2CppString_i32_0<PassData>(passName: __il::Gc<__il::Il2CppString>, passData: __il::ByRefMut<PassData>, file: __il::Gc<__il::Il2CppString>, line: i32) -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IUnsafeRenderGraphBuilder> = "AddUnsafePass";
            inst fn AddUnsafePass_ProfilingSampler_Il2CppString_i32_1<PassData>(passName: __il::Gc<__il::Il2CppString>, passData: __il::ByRefMut<PassData>, sampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>, file: __il::Gc<__il::Il2CppString>, line: i32) -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IUnsafeRenderGraphBuilder> = "AddUnsafePass";
            inst fn AllGlobals() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2_ValueCollection<i32, crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>;
            inst fn AllocateCulledPassResources(passInfo: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledPassInfo>);
            inst fn AreRendererListsEmpty(rendererLists: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle>>) -> bool;
            inst fn BeginProfilingSampler(sampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>, file: __il::Gc<__il::Il2CppString>, line: i32);
            inst fn BeginRecording(parameters: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphParameters>);
            inst fn Cleanup();
            inst fn CleanupDebugData();
            inst fn ClearCompiledGraph_0() = "ClearCompiledGraph";
            inst fn ClearCompiledGraph_RenderGraph_CompiledGraph__cordl_bool1(compiledGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledGraph>, useCompilationCaching: bool) = "ClearCompiledGraph";
            inst fn ClearGlobalBindings();
            inst fn ClearPassDebugMetadata();
            inst fn ClearRenderPasses();
            inst fn CompileNativeRenderGraph(graphHash: i32) -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::NativePassCompiler>;
            inst fn CompilePassImmediatly(pass: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>) -> __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledPassInfo>;
            inst fn CompileRenderGraph(graphHash: i32);
            inst fn ComputeGraphHash() -> i32;
            inst fn CountReferences();
            inst fn CreateBuffer_ByRef0(desc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::BufferDesc>) -> crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle = "CreateBuffer";
            inst fn CreateBuffer_ByRef1(graphicsBuffer: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle>) -> crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle = "CreateBuffer";
            inst fn CreateGizmoRendererList(camera: __il::ByRef<__il::Gc<crate::UnityEngine::Camera>>, gizmoSubset: __il::ByRef<crate::UnityEngine::Rendering::GizmoSubset>) -> crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle;
            inst fn CreateRendererList_ByRef0(desc: __il::ByRef<crate::UnityEngine::Rendering::RendererUtils::RendererListDesc>) -> crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle = "CreateRendererList";
            inst fn CreateRendererList_ByRef1(desc: __il::ByRef<crate::UnityEngine::Rendering::RendererListParams>) -> crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle = "CreateRendererList";
            inst fn CreateRendererLists();
            inst fn CreateShadowRendererList(shadowDrawingSettings: __il::ByRefMut<crate::UnityEngine::Rendering::ShadowDrawingSettings>) -> crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle;
            inst fn CreateSharedTexture(desc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>, explicitRelease: bool) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn CreateSkyboxRendererList_ByRef0(camera: __il::ByRef<__il::Gc<crate::UnityEngine::Camera>>) -> crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle = "CreateSkyboxRendererList";
            inst fn CreateSkyboxRendererList_Matrix4x4_Matrix4x4_1(camera: __il::ByRef<__il::Gc<crate::UnityEngine::Camera>>, projectionMatrix: crate::UnityEngine::Matrix4x4, viewMatrix: crate::UnityEngine::Matrix4x4) -> crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle = "CreateSkyboxRendererList";
            inst fn CreateSkyboxRendererList_Matrix4x4_Matrix4x4_Matrix4x4_Matrix4x4_2(camera: __il::ByRef<__il::Gc<crate::UnityEngine::Camera>>, projectionMatrixL: crate::UnityEngine::Matrix4x4, viewMatrixL: crate::UnityEngine::Matrix4x4, projectionMatrixR: crate::UnityEngine::Matrix4x4, viewMatrixR: crate::UnityEngine::Matrix4x4) -> crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle = "CreateSkyboxRendererList";
            inst fn CreateTextureIfInvalid(desc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>, texture: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn CreateTexture_ByRef0(desc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle = "CreateTexture";
            inst fn CreateTexture_TextureHandle1(texture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle = "CreateTexture";
            inst fn CreateUIOverlayRendererList_ByRef0(camera: __il::ByRef<__il::Gc<crate::UnityEngine::Camera>>) -> crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle = "CreateUIOverlayRendererList";
            inst fn CreateUIOverlayRendererList_ByRef1(camera: __il::ByRef<__il::Gc<crate::UnityEngine::Camera>>, uiSubset: __il::ByRef<crate::UnityEngine::Rendering::UISubset>) -> crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle = "CreateUIOverlayRendererList";
            inst fn CreateWireOverlayRendererList(camera: __il::ByRef<__il::Gc<crate::UnityEngine::Camera>>) -> crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle;
            inst fn CullRendererLists();
            inst fn CullUnusedPasses();
            inst fn EndFrame();
            inst fn EndProfilingSampler(sampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>, file: __il::Gc<__il::Il2CppString>, line: i32);
            inst fn EndRecordingAndExecute();
            inst fn Execute();
            inst fn ExecuteCompiledPass(passInfo: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledPassInfo>);
            inst fn ExecuteNativeRenderGraph();
            inst fn ExecutePassImmediately(pass: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>);
            inst fn ExecuteRenderGraph();
            inst fn FindTextureProducer(consumerPass: i32, info: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledResourceInfo>, index: __il::ByRefMut<i32>) -> i32;
            inst fn GenerateCompilerDebugData(debugData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData>>);
            inst fn GenerateDebugData();
            inst fn GetBufferDesc(graphicsBuffer: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle>) -> crate::UnityEngine::Rendering::RenderGraphModule::BufferDesc;
            inst fn GetCompiledPassInfos() -> __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledPassInfo>>;
            inst fn GetDebugData(executionName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData>;
            inst fn GetDefaultProfilingSampler(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>;
            inst fn GetFirstValidConsumerIndex(passIndex: i32, info: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledResourceInfo>) -> i32;
            inst fn GetFirstValidWriteIndex(info: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledResourceInfo>) -> i32;
            inst fn GetGlobal(globalPropertyId: i32) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle;
            inst fn GetImportedFallback(desc: crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc, fallback: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>) -> bool;
            inst fn GetLatestProducerIndex(passIndex: i32, info: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledResourceInfo>) -> i32;
            inst fn GetLatestValidReadIndex(info: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledResourceInfo>) -> i32;
            inst fn GetLatestValidWriteIndex(info: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledResourceInfo>) -> i32;
            static fn GetRegisteredRenderGraphs() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>>>;
            inst fn GetRenderTargetInfo(texture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle) -> crate::UnityEngine::Rendering::RenderGraphModule::RenderTargetInfo;
            inst fn GetTextureDesc(texture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc;
            inst fn GetWidgetList() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>;
            inst fn ImportBackbuffer_RenderTargetIdentifier1(rt: crate::UnityEngine::Rendering::RenderTargetIdentifier) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle = "ImportBackbuffer";
            inst fn ImportBackbuffer_RenderTargetInfo_ImportResourceParams0(rt: crate::UnityEngine::Rendering::RenderTargetIdentifier, info: crate::UnityEngine::Rendering::RenderGraphModule::RenderTargetInfo, importParams: crate::UnityEngine::Rendering::RenderGraphModule::ImportResourceParams) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle = "ImportBackbuffer";
            inst fn ImportBuffer(graphicsBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>, forceRelease: bool) -> crate::UnityEngine::Rendering::RenderGraphModule::BufferHandle;
            inst fn ImportRayTracingAccelerationStructure(accelStruct: __il::ByRef<__il::Gc<crate::UnityEngine::Rendering::RayTracingAccelerationStructure>>, name: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::Rendering::RenderGraphModule::RayTracingAccelerationStructureHandle;
            inst fn ImportTexture_ImportResourceParams1(rt: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, importParams: crate::UnityEngine::Rendering::RenderGraphModule::ImportResourceParams) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle = "ImportTexture";
            inst fn ImportTexture_RTHandle0(rt: __il::Gc<crate::UnityEngine::Rendering::RTHandle>) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle = "ImportTexture";
            inst fn ImportTexture_RenderTargetInfo_ImportResourceParams2(rt: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, info: crate::UnityEngine::Rendering::RenderGraphModule::RenderTargetInfo, importParams: crate::UnityEngine::Rendering::RenderGraphModule::ImportResourceParams) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle = "ImportTexture";
            inst fn ImportTexture__cordl_bool3(rt: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, isBuiltin: bool) -> crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle = "ImportTexture";
            inst fn InvalidateContext();
            inst fn IsGlobal(globalPropertyId: i32) -> bool;
            inst fn LogCulledPasses();
            inst fn LogFrameInformation();
            inst fn LogRenderPassBegin(passInfo: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledPassInfo>);
            inst fn LogRendererListsCreation();
            ctor fn New(name: __il::Gc<__il::Il2CppString>);
            inst fn OnPassAdded(pass: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>);
            inst fn PostRenderPassExecute(passInfo: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledPassInfo>, pass: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>, rgContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>);
            inst fn PreRenderPassExecute(passInfo: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledPassInfo>, pass: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>, rgContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>);
            inst fn PreRenderPassSetRenderTargets(passInfo: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledPassInfo>, pass: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>, rgContext: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::InternalRenderGraphContext>);
            inst fn RefreshSharedTextureDesc(handle: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, desc: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureDesc>);
            inst fn RegisterDebug(panel: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Panel>);
            inst fn ReleaseImmediateModeResources();
            inst fn ReleaseSharedTexture(texture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn RequestCaptureDebugData(executionName: __il::Gc<__il::Il2CppString>);
            inst fn SetGlobal(h: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, globalPropertyId: i32);
            inst fn TryCullPassAtIndex(passIndex: i32);
            inst fn UnRegisterDebug();
            inst fn UpdateAllSharedResourceLastFrameIndex();
            inst fn UpdateCurrentCompiledGraph(graphHash: i32, forceNoCaching: bool) -> bool;
            inst fn UpdateImportedResourceLifeTime(data: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData_ResourceData>, passList: __il::Gc<crate::System::Collections::Generic::List_1<i32>>);
            inst fn UpdatePassSynchronization(currentPassInfo: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledPassInfo>, producerPassInfo: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledPassInfo>, currentPassIndex: i32, lastProducer: i32, intLastSyncIndex: __il::ByRefMut<i32>);
            inst fn UpdateResourceAllocationAndSynchronization();
            inst fn UpdateResourceSynchronization(lastGraphicsPipeSync: __il::ByRefMut<i32>, lastComputePipeSync: __il::ByRefMut<i32>, currentPassIndex: i32, resource: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledResourceInfo>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            static fn add_onDebugDataCaptured(value: __il::Gc<crate::System::Action>);
            static fn add_onExecutionRegistered(value: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_OnExecutionRegisteredDelegate>);
            static fn add_onExecutionUnregistered(value: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_OnExecutionRegisteredDelegate>);
            static fn add_onGraphRegistered(value: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_OnGraphRegisteredDelegate>);
            static fn add_onGraphUnregistered(value: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_OnGraphRegisteredDelegate>);
            inst fn get_areAnySettingsActive() -> bool;
            inst fn get_debugParams() -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphDebugParams>;
            inst fn get_defaultResources() -> __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphDefaultResources>;
            static fn get_enableValidityChecks() -> bool;
            static fn get_isRenderGraphViewerActive() -> bool;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_nativeRenderPassesEnabled() -> bool;
            static fn remove_onDebugDataCaptured(value: __il::Gc<crate::System::Action>);
            static fn remove_onExecutionRegistered(value: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_OnExecutionRegisteredDelegate>);
            static fn remove_onExecutionUnregistered(value: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_OnExecutionRegisteredDelegate>);
            static fn remove_onGraphRegistered(value: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_OnGraphRegisteredDelegate>);
            static fn remove_onGraphUnregistered(value: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_OnGraphRegisteredDelegate>);
            static fn set_enableValidityChecks(value: bool);
            static fn set_isRenderGraphViewerActive(value: bool);
            inst fn set_name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_nativeRenderPassesEnabled(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraph+CompiledGraph")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraph/CompiledGraph", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+CompiledGraph")]
    class RenderGraph_CompiledGraph: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_ICompiledGraph,
        }
        fields {
            pub compiledResourcesInfos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledResourceInfo>>>>,
            pub compiledPassInfos: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledPassInfo>>,
            pub lastExecutionFrame: i32,
        }
        methods {
            inst fn Clear();
            inst fn InitResourceInfosData(resourceInfos: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_CompiledResourceInfo>>, count: i32);
            inst fn InitializeCompilationData(passes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>>>, resources: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphResourceRegistry>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraph+CompiledPassInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraph/CompiledPassInfo", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+CompiledPassInfo")]
    struct RenderGraph_CompiledPassInfo {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub index: i32,
            pub resourceCreateList: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Generic::List_1<i32>>>>,
            pub resourceReleaseList: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Generic::List_1<i32>>>>,
            pub fence: crate::UnityEngine::Rendering::GraphicsFence,
            pub refCount: i32,
            pub syncToPassIndex: i32,
            pub syncFromPassIndex: i32,
            pub enableAsyncCompute: bool,
            pub allowPassCulling: bool,
            pub needGraphicsFence: bool,
            pub culled: bool,
            pub culledByRendererList: bool,
            pub hasSideEffect: bool,
            pub enableFoveatedRasterization: bool,
        }
        methods {
            inst fn Reset(pass: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPass>, index: i32);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraph+CompiledResourceInfo"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraph/CompiledResourceInfo", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+CompiledResourceInfo")]
    struct RenderGraph_CompiledResourceInfo {
        fields {
            pub producers: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub consumers: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub refCount: i32,
            pub imported: bool,
        }
        methods {
            inst fn Reset();
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraph/DebugData", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData")]
    class RenderGraph_DebugData: __il::Il2CppObject {
        fields {
            pub passList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData_PassData>>,
            pub resourceLists: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData_ResourceData>>>>,
            pub isNRPCompiler: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData+BufferResourceData")]
            pub BufferResourceData = crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData_BufferResourceData;
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData+PassData")]
            pub PassData = crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData_PassData;
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData+PassScriptInfo")]
            pub PassScriptInfo = crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData_PassScriptInfo;
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData+ResourceData")]
            pub ResourceData = crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData_ResourceData;
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData+TextureResourceData")]
            pub TextureResourceData = crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData_TextureResourceData;
        }
        methods {
            inst fn Clear();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData+BufferResourceData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraph/DebugData/BufferResourceData", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData+BufferResourceData")]
    class RenderGraph_DebugData_BufferResourceData: __il::Il2CppObject {
        fields {
            pub count: i32,
            pub stride: i32,
            pub target: crate::UnityEngine::GraphicsBuffer_Target,
            pub usage: crate::UnityEngine::GraphicsBuffer_UsageFlags,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData+PassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraph/DebugData/PassData", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData+PassData")]
    struct RenderGraph_DebugData_PassData {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub _cordl_type: crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphPassType,
            pub resourceReadLists: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Generic::List_1<i32>>>>,
            pub resourceWriteLists: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Generic::List_1<i32>>>>,
            pub culled: bool,
            pub _cordl_async: bool,
            pub nativeSubPassIndex: i32,
            pub syncToPassIndex: i32,
            pub syncFromPassIndex: i32,
            pub generateDebugData: bool,
            pub nrpInfo: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData_PassData_NRPInfo>,
            pub scriptInfo: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData_PassScriptInfo>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData+PassData+NRPInfo")]
            pub NRPInfo = crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData_PassData_NRPInfo;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData+PassData+NRPInfo"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraph/DebugData/PassData/NRPInfo", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData+PassData+NRPInfo")]
    class RenderGraph_DebugData_PassData_NRPInfo: __il::Il2CppObject {
        fields {
            pub nativePassInfo: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData_PassData_NRPInfo_NativeRenderPassInfo>,
            pub textureFBFetchList: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub setGlobals: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub width: i32,
            pub height: i32,
            pub volumeDepth: i32,
            pub samples: i32,
            pub hasDepth: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData+PassData+NRPInfo+NativeRenderPassInfo")]
            pub NativeRenderPassInfo = crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData_PassData_NRPInfo_NativeRenderPassInfo;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData+PassData+NRPInfo+NativeRenderPassInfo"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraph/DebugData/PassData/NRPInfo/NativeRenderPassInfo", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData+PassData+NRPInfo+NativeRenderPassInfo")]
    class RenderGraph_DebugData_PassData_NRPInfo_NativeRenderPassInfo: __il::Il2CppObject {
        fields {
            pub passBreakReasoning: __il::Gc<__il::Il2CppString>,
            pub attachmentInfos: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData_PassData_NRPInfo_NativeRenderPassInfo_AttachmentInfo>>>,
            pub passCompatibility: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData_PassData_NRPInfo_NativeRenderPassInfo_PassCompatibilityInfo>>,
            pub mergedPassIds: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData+PassData+NRPInfo+NativeRenderPassInfo+AttachmentInfo")]
            pub AttachmentInfo = crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData_PassData_NRPInfo_NativeRenderPassInfo_AttachmentInfo;
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData+PassData+NRPInfo+NativeRenderPassInfo+PassCompatibilityInfo")]
            pub PassCompatibilityInfo = crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData_PassData_NRPInfo_NativeRenderPassInfo_PassCompatibilityInfo;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData+PassData+NRPInfo+NativeRenderPassInfo+AttachmentInfo"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraph/DebugData/PassData/NRPInfo/NativeRenderPassInfo/AttachmentInfo", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData+PassData+NRPInfo+NativeRenderPassInfo+AttachmentInfo")]
    class RenderGraph_DebugData_PassData_NRPInfo_NativeRenderPassInfo_AttachmentInfo: __il::Il2CppObject {
        fields {
            pub resourceName: __il::Gc<__il::Il2CppString>,
            pub loadReason: __il::Gc<__il::Il2CppString>,
            pub storeReason: __il::Gc<__il::Il2CppString>,
            pub storeMsaaReason: __il::Gc<__il::Il2CppString>,
            pub attachmentIndex: i32,
            pub attachment: crate::UnityEngine::Rendering::RenderGraphModule::NativeRenderPassCompiler::NativePassAttachment,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData+PassData+NRPInfo+NativeRenderPassInfo+PassCompatibilityInfo"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraph/DebugData/PassData/NRPInfo/NativeRenderPassInfo/PassCompatibilityInfo", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData+PassData+NRPInfo+NativeRenderPassInfo+PassCompatibilityInfo")]
    struct RenderGraph_DebugData_PassData_NRPInfo_NativeRenderPassInfo_PassCompatibilityInfo {
        fields {
            pub message: __il::Gc<__il::Il2CppString>,
            pub isCompatible: bool,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData+PassScriptInfo"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraph/DebugData/PassScriptInfo", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData+PassScriptInfo")]
    class RenderGraph_DebugData_PassScriptInfo: __il::Il2CppObject {
        fields {
            pub filePath: __il::Gc<__il::Il2CppString>,
            pub line: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData+ResourceData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraph/DebugData/ResourceData", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData+ResourceData")]
    struct RenderGraph_DebugData_ResourceData {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub imported: bool,
            pub creationPassIndex: i32,
            pub releasePassIndex: i32,
            pub consumerList: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub producerList: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub memoryless: bool,
            pub textureData: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData_TextureResourceData>,
            pub bufferData: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph_DebugData_BufferResourceData>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData+TextureResourceData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraph/DebugData/TextureResourceData", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+DebugData+TextureResourceData")]
    class RenderGraph_DebugData_TextureResourceData: __il::Il2CppObject {
        fields {
            pub width: i32,
            pub height: i32,
            pub depth: i32,
            pub bindMS: bool,
            pub samples: i32,
            pub format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat,
            pub clearBuffer: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraph+ICompiledGraph")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraph/ICompiledGraph", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+ICompiledGraph")]
    interface RenderGraph_ICompiledGraph {
        methods {
            virtual(0) fn Clear();
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraph+OnExecutionRegisteredDelegate"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraph/OnExecutionRegisteredDelegate", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+OnExecutionRegisteredDelegate")]
    class RenderGraph_OnExecutionRegisteredDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(graph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, executionName: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(graph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, executionName: __il::Gc<__il::Il2CppString>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraph+OnGraphRegisteredDelegate"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraph/OnGraphRegisteredDelegate", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+OnGraphRegisteredDelegate")]
    class RenderGraph_OnGraphRegisteredDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(graph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(graph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraph+ProfilingScopePassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraph/ProfilingScopePassData", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraph+ProfilingScopePassData")]
    class RenderGraph_ProfilingScopePassData: __il::Il2CppObject {
        fields {
            pub sampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
