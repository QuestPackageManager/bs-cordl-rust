use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeReferenceVolume")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeReferenceVolume", feature = "UnityEngine+Rendering+ProbeReferenceVolume")]
    class ProbeReferenceVolume: __il::Il2CppObject {
        fields {
            pub m_EmptyIndexBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub _probeVolumeDebug_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeDebug>,
            pub _subdivisionDebugColors_k__BackingField: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>,
            pub m_DebugMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub m_DebugItems: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>,
            pub m_DebugMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_DebugProbeSamplingMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub m_ProbeSamplingDebugMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_ProbeSamplingDebugMaterial02: __il::Gc<crate::UnityEngine::Material>,
            pub m_DisplayNumbersTexture: __il::Gc<crate::UnityEngine::Texture>,
            pub m_DebugOffsetMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub m_DebugOffsetMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_DebugFragmentationMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_DebugFrustumPlanes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Plane>>,
            pub m_DebugScenarioNames: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GUIContent>>>,
            pub m_DebugScenarioValues: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_DebugActiveSceneGUID: __il::Gc<__il::Il2CppString>,
            pub m_DebugActiveScenario: __il::Gc<__il::Il2CppString>,
            pub m_DebugScenarioField: __il::Gc<crate::UnityEngine::Rendering::DebugUI_EnumField>,
            pub realtimeSubdivisionInfo: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::Bounds, __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::ProbeBrickIndex_Brick>>>>,
            pub m_MaxSubdivVisualizedIsMaxAvailable: bool,
            pub m_LoadMaxCellsPerFrame: bool,
            pub m_NumberOfCellsLoadedPerFrame: i32,
            pub m_NumberOfCellsBlendedPerFrame: i32,
            pub m_TurnoverRate: f32,
            pub m_LoadedCells: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<__il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>>>,
            pub m_ToBeLoadedCells: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<__il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>>>,
            pub m_WorseLoadedCells: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<__il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>>>,
            pub m_BestToBeLoadedCells: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<__il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>>>,
            pub m_TempCellToLoadList: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<__il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>>>,
            pub m_TempCellToUnloadList: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<__il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>>>,
            pub m_LoadedBlendingCells: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<__il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>>>,
            pub m_ToBeLoadedBlendingCells: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<__il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>>>,
            pub m_TempBlendingCellToLoadList: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<__il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>>>,
            pub m_TempBlendingCellToUnloadList: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<__il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>>>,
            pub m_FrozenCameraPosition: crate::UnityEngine::Vector3,
            pub m_FrozenCameraDirection: crate::UnityEngine::Vector3,
            pub m_IndexDefragmentationInProgress: bool,
            pub m_DefragIndex: __il::Gc<crate::UnityEngine::Rendering::ProbeBrickIndex>,
            pub m_DefragCellIndices: __il::Gc<crate::UnityEngine::Rendering::ProbeGlobalIndirection>,
            pub m_IndexDefragCells: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<__il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>>>,
            pub m_TempIndexDefragCells: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<__il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>>>,
            pub minStreamingScore: f32,
            pub maxStreamingScore: f32,
            pub m_StreamingQueue: __il::Gc<crate::System::Collections::Generic::Queue_1<__il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingRequest>>>,
            pub m_ActiveStreamingRequests: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingRequest>>>,
            pub m_StreamingRequestsPool: __il::Gc<crate::UnityEngine::Rendering::ObjectPool_1<__il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingRequest>>>,
            pub m_DiskStreamingUseCompute: bool,
            pub m_ScratchBufferPool: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeScratchBufferPool>,
            pub m_OnStreamingComplete: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingRequest_OnStreamingCompleteDelegate>,
            pub m_OnBlendingStreamingComplete: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingRequest_OnStreamingCompleteDelegate>,
            pub m_IsInitialized: bool,
            pub m_SupportScenarios: bool,
            pub m_SupportScenarioBlending: bool,
            pub m_ForceNoDiskStreaming: bool,
            pub m_SupportDiskStreaming: bool,
            pub m_SupportGPUStreaming: bool,
            pub m_UseStreamingAssets: bool,
            pub m_MinBrickSize: f32,
            pub m_MaxSubdivision: i32,
            pub m_ProbeOffset: crate::UnityEngine::Vector3,
            pub m_Pool: __il::Gc<crate::UnityEngine::Rendering::ProbeBrickPool>,
            pub m_Index: __il::Gc<crate::UnityEngine::Rendering::ProbeBrickIndex>,
            pub m_CellIndices: __il::Gc<crate::UnityEngine::Rendering::ProbeGlobalIndirection>,
            pub m_BlendingPool: __il::Gc<crate::UnityEngine::Rendering::ProbeBrickBlendingPool>,
            pub m_TmpSrcChunks: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ProbeBrickPool_BrickChunkAlloc>>,
            pub m_PositionOffsets: __il::Gc<__il::Il2CppArray<f32>>,
            pub m_CurrGlobalBounds: crate::UnityEngine::Bounds,
            pub cells: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>>>,
            pub m_CellPool: __il::Gc<crate::UnityEngine::Rendering::ObjectPool_1<__il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>>>,
            pub m_TemporaryDataLocation: crate::UnityEngine::Rendering::ProbeBrickPool_DataLocation,
            pub m_TemporaryDataLocationMemCost: i32,
            pub sceneData: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeSceneData>,
            pub minLoadedCellPos: crate::UnityEngine::Vector3Int,
            pub maxLoadedCellPos: crate::UnityEngine::Vector3Int,
            pub retrieveExtraDataAction: __il::Gc<crate::System::Action_1<crate::UnityEngine::Rendering::ProbeReferenceVolume_ExtraDataActionInput>>,
            pub checksDuringBakeAction: __il::Gc<crate::System::Action>,
            pub m_PendingScenesToBeLoaded: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::System::ValueTuple_2<__il::Gc<crate::UnityEngine::Rendering::ProbeVolumeBakingSet>, __il::Gc<crate::System::Collections::Generic::List_1<i32>>>>>,
            pub m_PendingScenesToBeUnloaded: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Collections::Generic::List_1<i32>>>>,
            pub m_ActiveScenes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub m_CurrentBakingSetReference: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeBakingSetWeakReference>,
            pub m_LazyBakingSetReference: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeBakingSetWeakReference>,
            pub m_NeedLoadAsset: bool,
            pub m_ProbeReferenceVolumeInit: bool,
            pub m_EnabledBySRP: bool,
            pub m_VertexSampling: bool,
            pub m_NeedsIndexRebuild: bool,
            pub m_HasChangedIndex: bool,
            pub m_CBShaderID: i32,
            pub m_MemoryBudget: crate::UnityEngine::Rendering::ProbeVolumeTextureMemoryBudget,
            pub m_BlendingMemoryBudget: crate::UnityEngine::Rendering::ProbeVolumeBlendingTextureMemoryBudget,
            pub m_SHBands: crate::UnityEngine::Rendering::ProbeVolumeSHBands,
            pub clearAssetsOnVolumeClear: bool,
            pub _perSceneDataList_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::ProbeVolumePerSceneData>>>,
        }
        consts {
            kIndexFragmentationThreshold: f32 = 0.2f32;
            kMaxCellLoadedPerFrame: i32 = 10i32;
            kProbesPerBatch: i32 = 511i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+ProbeReferenceVolume+BufferLayoutBuilder")]
            pub BufferLayoutBuilder = crate::UnityEngine::Rendering::ProbeReferenceVolume_BufferLayoutBuilder;
            #[cfg(feature = "UnityEngine+Rendering+ProbeReferenceVolume+Cell")]
            pub Cell = crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell;
            #[cfg(feature = "UnityEngine+Rendering+ProbeReferenceVolume+CellBlendingInfo")]
            pub CellBlendingInfo = crate::UnityEngine::Rendering::ProbeReferenceVolume_CellBlendingInfo;
            #[cfg(feature = "UnityEngine+Rendering+ProbeReferenceVolume+CellData")]
            pub CellData = crate::UnityEngine::Rendering::ProbeReferenceVolume_CellData;
            #[cfg(feature = "UnityEngine+Rendering+ProbeReferenceVolume+CellDesc")]
            pub CellDesc = crate::UnityEngine::Rendering::ProbeReferenceVolume_CellDesc;
            #[cfg(feature = "UnityEngine+Rendering+ProbeReferenceVolume+CellIndexInfo")]
            pub CellIndexInfo = crate::UnityEngine::Rendering::ProbeReferenceVolume_CellIndexInfo;
            #[cfg(feature = "UnityEngine+Rendering+ProbeReferenceVolume+CellInstancedDebugProbes")]
            pub CellInstancedDebugProbes = crate::UnityEngine::Rendering::ProbeReferenceVolume_CellInstancedDebugProbes;
            #[cfg(feature = "UnityEngine+Rendering+ProbeReferenceVolume+CellPoolInfo")]
            pub CellPoolInfo = crate::UnityEngine::Rendering::ProbeReferenceVolume_CellPoolInfo;
            #[cfg(feature = "UnityEngine+Rendering+ProbeReferenceVolume+CellStreamingInfo")]
            pub CellStreamingInfo = crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingInfo;
            #[cfg(feature = "UnityEngine+Rendering+ProbeReferenceVolume+CellStreamingRequest")]
            pub CellStreamingRequest = crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingRequest;
            #[cfg(feature = "UnityEngine+Rendering+ProbeReferenceVolume+CellStreamingScratchBuffer")]
            pub CellStreamingScratchBuffer = crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingScratchBuffer;
            #[cfg(feature = "UnityEngine+Rendering+ProbeReferenceVolume+CellStreamingScratchBufferLayout")]
            pub CellStreamingScratchBufferLayout = crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingScratchBufferLayout;
            #[cfg(feature = "UnityEngine+Rendering+ProbeReferenceVolume+DiskStreamingRequest")]
            pub DiskStreamingRequest = crate::UnityEngine::Rendering::ProbeReferenceVolume_DiskStreamingRequest;
            #[cfg(feature = "UnityEngine+Rendering+ProbeReferenceVolume+ExtraDataActionInput")]
            pub ExtraDataActionInput = crate::UnityEngine::Rendering::ProbeReferenceVolume_ExtraDataActionInput;
            #[cfg(feature = "UnityEngine+Rendering+ProbeReferenceVolume+IndirectionEntryInfo")]
            pub IndirectionEntryInfo = crate::UnityEngine::Rendering::ProbeReferenceVolume_IndirectionEntryInfo;
            #[cfg(feature = "UnityEngine+Rendering+ProbeReferenceVolume+RefVolTransform")]
            pub RefVolTransform = crate::UnityEngine::Rendering::ProbeReferenceVolume_RefVolTransform;
            #[cfg(feature = "UnityEngine+Rendering+ProbeReferenceVolume+RenderFragmentationOverlayPassData")]
            pub RenderFragmentationOverlayPassData = crate::UnityEngine::Rendering::ProbeReferenceVolume_RenderFragmentationOverlayPassData;
            #[cfg(feature = "UnityEngine+Rendering+ProbeReferenceVolume+RuntimeResources")]
            pub RuntimeResources = crate::UnityEngine::Rendering::ProbeReferenceVolume_RuntimeResources;
            #[cfg(feature = "UnityEngine+Rendering+ProbeReferenceVolume+ShaderIDs")]
            pub ShaderIDs = crate::UnityEngine::Rendering::ProbeReferenceVolume_ShaderIDs;
            #[cfg(feature = "UnityEngine+Rendering+ProbeReferenceVolume+Volume")]
            pub Volume = crate::UnityEngine::Rendering::ProbeReferenceVolume_Volume;
        }
        methods {
            inst fn AddBlendingBricks(cell: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>) -> bool;
            inst fn AddBricks(cell: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>) -> bool;
            inst fn AddCell(cellIndex: i32);
            inst fn AddPendingSceneLoading(sceneGUID: __il::Gc<__il::Il2CppString>, bakingSet: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeBakingSet>);
            inst fn AddPendingSceneRemoval(sceneGUID: __il::Gc<__il::Il2CppString>);
            inst fn AllocateScratchBufferPoolIfNeeded();
            inst fn BindAPVRuntimeResources(cmdBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, isProbeVolumeEnabled: bool);
            inst fn BlendLightingScenario(otherScenario: __il::Gc<__il::Il2CppString>, blendingFactor: f32);
            static fn BlendingComparer(a: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>, b: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>) -> i32;
            inst fn BrickSize(subdivisionLevel: i32) -> f32;
            inst fn CancelBlendingStreamingRequest(cell: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>);
            inst fn CancelStreamingRequest(cell: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>);
            static fn CellSize(subdivisionLevel: i32) -> i32;
            inst fn Cleanup();
            inst fn CleanupDebug();
            inst fn CleanupLoadedData();
            inst fn CleanupStreaming();
            inst fn Clear();
            inst fn ClearDebugData();
            inst fn ComputeBestToBeLoadedCells(cameraPosition: crate::UnityEngine::Vector3, cameraDirection: crate::UnityEngine::Vector3);
            inst fn ComputeBlendingScore(cells: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<__il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>>>, worstScore: f32);
            inst fn ComputeCellGlobalInfo();
            static fn ComputeCellStreamingScore(cell: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>, cameraPosition: crate::UnityEngine::Vector3, cameraDirection: crate::UnityEngine::Vector3);
            inst fn ComputeEntryMinMax(entryInfo: __il::ByRefMut<crate::UnityEngine::Rendering::ProbeReferenceVolume_IndirectionEntryInfo>, bricks: crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::ProbeBrickIndex_Brick>);
            inst fn ComputeMinMaxStreamingScore();
            inst fn ComputeStreamingScore(cameraPosition: crate::UnityEngine::Vector3, cameraDirection: crate::UnityEngine::Vector3, cells: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<__il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>>>);
            inst fn ComputeStreamingScoreAndWorseLoadedCells(cameraPosition: crate::UnityEngine::Vector3, cameraDirection: crate::UnityEngine::Vector3);
            inst fn CreateInstancedProbes(cell: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>) -> __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellInstancedDebugProbes>;
            inst fn DataHasBeenLoaded() -> bool;
            inst fn DebugCellIndexChanged<T>(field: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Field_1<T>>, value: T);
            static fn DecodeSkyShadingDirection(directionIndex: u32) -> crate::UnityEngine::Vector3;
            static fn DecompressSH(shv: __il::ByRefMut<crate::UnityEngine::Rendering::SphericalHarmonicsL2>);
            static fn DefragComparer(a: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>, b: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>) -> i32;
            inst fn DeinitProbeReferenceVolume();
            inst fn DrawProbeDebug(camera: __il::Gc<crate::UnityEngine::Camera>, exposureTexture: __il::Gc<crate::UnityEngine::Texture>);
            inst fn EnableMaxCellStreaming(value: bool);
            inst fn FindWorstBlendingCellToBeLoaded() -> i32;
            inst fn ForceMemoryBudget(budget: crate::UnityEngine::Rendering::ProbeVolumeTextureMemoryBudget);
            inst fn ForceNoDiskStreaming(state: bool);
            inst fn ForceSHBand(shBands: crate::UnityEngine::Rendering::ProbeVolumeSHBands);
            inst fn GetCellBounds(cellPosition: crate::UnityEngine::Vector3) -> crate::UnityEngine::Bounds;
            inst fn GetDistanceBetweenProbes(subdivisionLevel: i32) -> f32;
            inst fn GetEntrySize() -> f32;
            inst fn GetEntrySubdivLevel() -> i32;
            inst fn GetFlattenedProbeData(scenario: __il::Gc<__il::Il2CppString>, positions: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>>, irradiance: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::SphericalHarmonicsL2>>>, validity: __il::ByRefMut<__il::Gc<__il::Il2CppArray<f32>>>, occlusion: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>>, skyOcclusion: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>>, skyOcclusionDirections: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>>, virtualOffset: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>>) -> bool;
            inst fn GetGlobalIndirectionEntryMaxSubdiv() -> i32;
            inst fn GetMaxSubdivision_0() -> i32 = "GetMaxSubdivision";
            inst fn GetMaxSubdivision_f32_1(multiplier: f32) -> i32 = "GetMaxSubdivision";
            static fn GetNumberOfBricksAtSubdiv(entryInfo: crate::UnityEngine::Rendering::ProbeReferenceVolume_IndirectionEntryInfo) -> i32;
            inst fn GetProbeSamplingDebugResources(camera: __il::Gc<crate::UnityEngine::Camera>, resultBuffer: __il::ByRefMut<__il::Gc<crate::UnityEngine::GraphicsBuffer>>, coords: __il::ByRefMut<crate::UnityEngine::Vector2>) -> bool;
            inst fn GetRuntimeResources() -> crate::UnityEngine::Rendering::ProbeReferenceVolume_RuntimeResources;
            static fn GetSceneGUID(scene: crate::UnityEngine::SceneManagement::Scene) -> __il::Gc<__il::Il2CppString>;
            inst fn GetSourceLocations(count: i32, chunkSize: i32, dataLoc: crate::UnityEngine::Rendering::ProbeBrickPool_DataLocation) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ProbeBrickPool_BrickChunkAlloc>>;
            inst fn GetVideoMemoryCost() -> i32;
            inst fn HasActiveStreamingRequest(cell: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>) -> bool;
            inst fn InitProbeReferenceVolume();
            inst fn InitStreaming();
            inst fn Initialize(parameters: __il::ByRef<crate::UnityEngine::Rendering::ProbeVolumeSystemParameters>);
            inst fn InitializeDebug();
            inst fn InitializeGlobalIndirection();
            inst fn IsProbeSamplingDebugEnabled() -> bool;
            inst fn LoadAllCells();
            inst fn LoadCell(cell: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>, ignoreErrorLog: bool) -> bool;
            inst fn LoadCells(cellIndices: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) -> bool;
            inst fn LogStreaming(log: __il::Gc<__il::Il2CppString>);
            inst fn MaxBrickSize() -> f32;
            inst fn MinBrickSize() -> f32;
            inst fn MinDistanceBetweenProbes() -> f32;
            ctor fn New();
            inst fn OnBlendingStreamingComplete(request: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingRequest>, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            inst fn OnClearLightingdata();
            inst fn OnStreamingComplete(request: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingRequest>, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            inst fn PerformPendingDeletion();
            inst fn PerformPendingIndexChangeAndInit();
            inst fn PerformPendingLoading();
            inst fn PerformPendingOperations();
            inst fn ProbeOffset() -> crate::UnityEngine::Vector3;
            inst fn ProcessDiskStreamingRequest(request: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingRequest>) -> bool;
            inst fn ProcessNewRequests();
            inst fn ProcessScheduledBakingSet() -> bool;
            inst fn PushDiskStreamingRequest(cell: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>, scenario: __il::Gc<__il::Il2CppString>, poolIndex: i32, onStreamingComplete: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingRequest_OnStreamingCompleteDelegate>);
            inst fn RegisterBakingSet(data: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumePerSceneData>);
            inst fn RegisterDebug();
            inst fn RegisterPerSceneData(data: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumePerSceneData>);
            inst fn ReleaseBricks(cell: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>);
            inst fn ReleasePoolChunks(chunkList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ProbeBrickPool_BrickChunkAlloc>>);
            inst fn RemoveCell(cellIndex: i32);
            inst fn RemovePendingScene(sceneGUID: __il::Gc<__il::Il2CppString>, cellList: __il::Gc<crate::System::Collections::Generic::List_1<i32>>);
            inst fn RenderDebug_ProbeVolumesOptions_Texture1(camera: __il::Gc<crate::UnityEngine::Camera>, options: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumesOptions>, exposureTexture: __il::Gc<crate::UnityEngine::Texture>) = "RenderDebug";
            inst fn RenderDebug_Texture0(camera: __il::Gc<crate::UnityEngine::Camera>, exposureTexture: __il::Gc<crate::UnityEngine::Texture>) = "RenderDebug";
            inst fn RenderFragmentationOverlay(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, colorBuffer: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, depthBuffer: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, debugOverlay: __il::Gc<crate::UnityEngine::Rendering::DebugOverlay>);
            inst fn ReservePoolChunks(brickCount: i32, chunkList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ProbeBrickPool_BrickChunkAlloc>>, ignoreErrorLog: bool) -> bool;
            inst fn ResetDebugViewToMaxSubdiv();
            inst fn ScenarioBlendingChanged(scenarioChanged: bool);
            inst fn ScheduleBakingSet(bakingSet: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeBakingSet>) -> bool;
            inst fn SetActiveBakingSet(bakingSet: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeBakingSet>);
            inst fn SetActiveScenario(scenario: __il::Gc<__il::Il2CppString>, verbose: bool);
            inst fn SetActiveScene(scene: crate::UnityEngine::SceneManagement::Scene);
            inst fn SetBakingSetAsCurrent(bakingSet: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeBakingSet>);
            inst fn SetEnableStateFromSRP(srpEnablesPV: bool);
            inst fn SetMaxSubdivision(maxSubdivision: i32);
            inst fn SetNumberOfCellsLoadedPerFrame(numberOfCells: i32);
            inst fn SetSubdivisionDimensions(minBrickSize: f32, maxSubdiv: i32, offset: crate::UnityEngine::Vector3);
            inst fn SetVertexSamplingEnabled(value: bool);
            inst fn ShouldCullCell_Il2CppArray_i32_1(cellPosition: crate::UnityEngine::Vector3, adjustmentVolumeBounds: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>, adjustmentVolumeCount: i32) -> bool = "ShouldCullCell";
            inst fn ShouldCullCell_Transform_Il2CppArray0(cellPosition: crate::UnityEngine::Vector3, cameraTransform: __il::Gc<crate::UnityEngine::Transform>, frustumPlanes: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Plane>>) -> bool = "ShouldCullCell";
            inst fn StartIndexDefragmentation();
            inst fn TryCreateDebugRenderData() -> bool;
            inst fn TryGetPerSceneData(sceneGUID: __il::Gc<__il::Il2CppString>, perSceneData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::ProbeVolumePerSceneData>>) -> bool;
            inst fn TryLoadBlendingCell(cell: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>, loadedCells: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<__il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>>>) -> bool;
            inst fn TryLoadCell(cell: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>, shBudget: __il::ByRefMut<i32>, indexBudget: __il::ByRefMut<i32>, loadedCells: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<__il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>>>) -> bool;
            inst fn UnloadAllBlendingCells();
            inst fn UnloadAllCells();
            inst fn UnloadBakingSet();
            inst fn UnloadBlendingCell_DynamicArray_1_0(cell: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>, unloadedCells: __il::Gc<crate::UnityEngine::Rendering::DynamicArray_1<__il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>>>) = "UnloadBlendingCell";
            inst fn UnloadBlendingCell_ProbeReferenceVolume_Cell1(cell: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>) = "UnloadBlendingCell";
            inst fn UnloadCell(cell: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>);
            inst fn UnregisterDebug(destroyPanel: bool);
            inst fn UnregisterPerSceneData(data: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumePerSceneData>);
            inst fn UpdateActiveRequests(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            inst fn UpdateBlendingCellStreaming(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            inst fn UpdateCellIndex(cell: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>);
            inst fn UpdateCellStreaming_CommandBuffer_Camera0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, camera: __il::Gc<crate::UnityEngine::Camera>) = "UpdateCellStreaming";
            inst fn UpdateCellStreaming_ProbeVolumesOptions1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, camera: __il::Gc<crate::UnityEngine::Camera>, options: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumesOptions>) = "UpdateCellStreaming";
            inst fn UpdateConstantBuffer(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, parameters: crate::UnityEngine::Rendering::ProbeVolumeShadingParameters);
            inst fn UpdateDataLocationTexture<T>(output: __il::Gc<crate::UnityEngine::Texture>, input: crate::Unity::Collections::NativeArray_1<T>);
            static fn UpdateDebugFromSelection(_AdjustmentVolumeBounds: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>>, _AdjustmentVolumeCount: __il::ByRefMut<i32>);
            inst fn UpdateDiskStreaming(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            inst fn UpdateIndexDefragmentation();
            inst fn UpdatePoolAndIndex(cell: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>, dataBuffer: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingScratchBuffer>, layout: crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingScratchBufferLayout, poolIndex: i32, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            inst fn UpdatePool_CommandBuffer_List_1_ProbeReferenceVolume_CellStreamingScratchBuffer_ProbeReferenceVolume_CellStreamingScratchBufferLayout_i32_1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, chunkList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ProbeBrickPool_BrickChunkAlloc>>, dataBuffer: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingScratchBuffer>, layout: crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingScratchBufferLayout, poolIndex: i32) = "UpdatePool";
            inst fn UpdatePool_List_1_ProbeReferenceVolume_CellData_PerScenarioData_NativeArray_1_NativeArray_1_NativeArray_1_i32_i32_0(chunkList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ProbeBrickPool_BrickChunkAlloc>>, data: crate::UnityEngine::Rendering::ProbeReferenceVolume_CellData_PerScenarioData, validityNeighMaskData: crate::Unity::Collections::NativeArray_1<u8>, skyOcclusionL0L1Data: crate::Unity::Collections::NativeArray_1<u16>, skyShadingDirectionIndices: crate::Unity::Collections::NativeArray_1<u8>, chunkIndex: i32, poolIndex: i32) = "UpdatePool";
            inst fn UpdateShaderVariablesProbeVolumes(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, probeVolumeOptions: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumesOptions>, taaFrameIndex: i32, supportRenderingLayers: bool) -> bool;
            inst fn UpdateSharedData(chunkList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ProbeBrickPool_BrickChunkAlloc>>, validityNeighMaskData: crate::Unity::Collections::NativeArray_1<u8>, skyOcclusionData: crate::Unity::Collections::NativeArray_1<u16>, skyShadingDirectionIndices: crate::Unity::Collections::NativeArray_1<u8>, chunkIndex: i32);
            inst fn UpdateValidityTextureWithoutMask(output: __il::Gc<crate::UnityEngine::Texture>, input: crate::Unity::Collections::NativeArray_1<u8>);
            inst fn _RegisterDebug_b__42_10(value: bool) = "<RegisterDebug>b__42_10";
            inst fn _RegisterDebug_b__42_11() -> bool = "<RegisterDebug>b__42_11";
            inst fn _RegisterDebug_b__42_12() -> i32 = "<RegisterDebug>b__42_12";
            inst fn _RegisterDebug_b__42_13(value: i32) = "<RegisterDebug>b__42_13";
            inst fn _RegisterDebug_b__42_14() -> i32 = "<RegisterDebug>b__42_14";
            inst fn _RegisterDebug_b__42_15(value: i32) = "<RegisterDebug>b__42_15";
            inst fn _RegisterDebug_b__42_16() -> f32 = "<RegisterDebug>b__42_16";
            inst fn _RegisterDebug_b__42_17(value: f32) = "<RegisterDebug>b__42_17";
            inst fn _RegisterDebug_b__42_2() -> bool = "<RegisterDebug>b__42_2";
            inst fn _RegisterDebug_b__42_20() -> f32 = "<RegisterDebug>b__42_20";
            inst fn _RegisterDebug_b__42_21(value: f32) = "<RegisterDebug>b__42_21";
            inst fn _RegisterDebug_b__42_22() -> bool = "<RegisterDebug>b__42_22";
            inst fn _RegisterDebug_b__42_23() -> i32 = "<RegisterDebug>b__42_23";
            inst fn _RegisterDebug_b__42_24(v: i32) = "<RegisterDebug>b__42_24";
            inst fn _RegisterDebug_b__42_26() -> i32 = "<RegisterDebug>b__42_26";
            inst fn _RegisterDebug_b__42_27() -> i32 = "<RegisterDebug>b__42_27";
            inst fn _RegisterDebug_b__42_28(v: i32) = "<RegisterDebug>b__42_28";
            inst fn _RegisterDebug_b__42_3(value: bool) = "<RegisterDebug>b__42_3";
            inst fn _RegisterDebug_b__42_30() -> i32 = "<RegisterDebug>b__42_30";
            inst fn _RegisterDebug_b__42_31() -> bool = "<RegisterDebug>b__42_31";
            inst fn _RegisterDebug_b__42_32(value: bool) = "<RegisterDebug>b__42_32";
            inst fn _RegisterDebug_b__42_33() -> bool = "<RegisterDebug>b__42_33";
            inst fn _RegisterDebug_b__42_34() -> f32 = "<RegisterDebug>b__42_34";
            inst fn _RegisterDebug_b__42_35(value: f32) = "<RegisterDebug>b__42_35";
            inst fn _RegisterDebug_b__42_38() -> bool = "<RegisterDebug>b__42_38";
            inst fn _RegisterDebug_b__42_39(value: bool) = "<RegisterDebug>b__42_39";
            inst fn _RegisterDebug_b__42_4() -> bool = "<RegisterDebug>b__42_4";
            inst fn _RegisterDebug_b__42_40() -> bool = "<RegisterDebug>b__42_40";
            inst fn _RegisterDebug_b__42_41(value: bool) = "<RegisterDebug>b__42_41";
            inst fn _RegisterDebug_b__42_42() -> bool = "<RegisterDebug>b__42_42";
            inst fn _RegisterDebug_b__42_43() -> f32 = "<RegisterDebug>b__42_43";
            inst fn _RegisterDebug_b__42_44(value: f32) = "<RegisterDebug>b__42_44";
            inst fn _RegisterDebug_b__42_47() -> bool = "<RegisterDebug>b__42_47";
            inst fn _RegisterDebug_b__42_48() -> f32 = "<RegisterDebug>b__42_48";
            inst fn _RegisterDebug_b__42_49(value: f32) = "<RegisterDebug>b__42_49";
            inst fn _RegisterDebug_b__42_5(value: bool) = "<RegisterDebug>b__42_5";
            inst fn _RegisterDebug_b__42_51() -> bool = "<RegisterDebug>b__42_51";
            inst fn _RegisterDebug_b__42_52(value: bool) = "<RegisterDebug>b__42_52";
            inst fn _RegisterDebug_b__42_53() -> bool = "<RegisterDebug>b__42_53";
            inst fn _RegisterDebug_b__42_54(value: bool) = "<RegisterDebug>b__42_54";
            inst fn _RegisterDebug_b__42_55() -> bool = "<RegisterDebug>b__42_55";
            inst fn _RegisterDebug_b__42_56() -> bool = "<RegisterDebug>b__42_56";
            inst fn _RegisterDebug_b__42_57(value: bool) = "<RegisterDebug>b__42_57";
            inst fn _RegisterDebug_b__42_58() -> bool = "<RegisterDebug>b__42_58";
            inst fn _RegisterDebug_b__42_59(value: bool) = "<RegisterDebug>b__42_59";
            inst fn _RegisterDebug_b__42_6() -> f32 = "<RegisterDebug>b__42_6";
            inst fn _RegisterDebug_b__42_67() -> bool = "<RegisterDebug>b__42_67";
            inst fn _RegisterDebug_b__42_68(value: bool) = "<RegisterDebug>b__42_68";
            inst fn _RegisterDebug_b__42_69() -> bool = "<RegisterDebug>b__42_69";
            inst fn _RegisterDebug_b__42_7(value: f32) = "<RegisterDebug>b__42_7";
            inst fn _RegisterDebug_b__42_71() -> bool = "<RegisterDebug>b__42_71";
            inst fn _RegisterDebug_b__42_72(value: bool) = "<RegisterDebug>b__42_72";
            inst fn _RegisterDebug_b__42_73() -> bool = "<RegisterDebug>b__42_73";
            inst fn _RegisterDebug_b__42_74(value: bool) = "<RegisterDebug>b__42_74";
            inst fn _RegisterDebug_b__42_83() -> i32 = "<RegisterDebug>b__42_83";
            inst fn _RegisterDebug_b__42_84(value: i32) = "<RegisterDebug>b__42_84";
            inst fn _RegisterDebug_b__42_85() -> i32 = "<RegisterDebug>b__42_85";
            inst fn _RegisterDebug_b__42_86(value: i32) = "<RegisterDebug>b__42_86";
            inst fn _RegisterDebug_b__42_9() -> bool = "<RegisterDebug>b__42_9";
            inst fn _RegisterDebug_g__RefreshDebug_42_0<T>(field: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Field_1<T>>, value: T) = "<RegisterDebug>g__RefreshDebug|42_0";
            inst fn _RegisterDebug_g__RefreshScenarioNames_42_75(guid: __il::Gc<__il::Il2CppString>) = "<RegisterDebug>g__RefreshScenarioNames|42_75";
            inst fn _ctor() = ".ctor";
            inst fn get_currentBakingSet() -> __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeBakingSet>;
            inst fn get_debugMesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            inst fn get_diskStreamingEnabled() -> bool;
            inst fn get_enabledBySRP() -> bool;
            inst fn get_globalBounds() -> crate::UnityEngine::Bounds;
            inst fn get_gpuStreamingEnabled() -> bool;
            inst fn get_hasUnloadedCells() -> bool;
            inst fn get_indexFragmentationRate() -> f32;
            static fn get_instance() -> __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume>;
            inst fn get_isInitialized() -> bool;
            inst fn get_lightingScenario() -> __il::Gc<__il::Il2CppString>;
            inst fn get_loadMaxCellsPerFrame() -> bool;
            inst fn get_m_CurrentBakingSet() -> __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeBakingSet>;
            inst fn get_m_LazyBakingSet() -> __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeBakingSet>;
            inst fn get_memoryBudget() -> crate::UnityEngine::Rendering::ProbeVolumeTextureMemoryBudget;
            inst fn get_numberOfCellsBlendedPerFrame() -> i32;
            inst fn get_numberOfCellsLoadedPerFrame() -> i32;
            inst fn get_otherScenario() -> __il::Gc<__il::Il2CppString>;
            inst fn get_perSceneDataList() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::ProbeVolumePerSceneData>>>;
            inst fn get_probeOcclusion() -> bool;
            inst fn get_probeVolumeDebug() -> __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeDebug>;
            inst fn get_scenarioBlendingFactor() -> f32;
            inst fn get_shBands() -> crate::UnityEngine::Rendering::ProbeVolumeSHBands;
            inst fn get_skyOcclusion() -> bool;
            inst fn get_skyOcclusionShadingDirection() -> bool;
            inst fn get_subdivisionDebugColors() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>;
            inst fn get_supportLightingScenarios() -> bool;
            inst fn get_supportScenarioBlending() -> bool;
            inst fn get_turnoverRate() -> f32;
            inst fn get_useRenderingLayers() -> bool;
            inst fn get_vertexSampling() -> bool;
            inst fn set_globalBounds(value: crate::UnityEngine::Bounds);
            inst fn set_lightingScenario(value: __il::Gc<__il::Il2CppString>);
            inst fn set_loadMaxCellsPerFrame(value: bool);
            inst fn set_m_CurrentBakingSet(value: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeBakingSet>);
            inst fn set_m_LazyBakingSet(value: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeBakingSet>);
            inst fn set_numberOfCellsBlendedPerFrame(value: i32);
            inst fn set_perSceneDataList(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::ProbeVolumePerSceneData>>>);
            inst fn set_scenarioBlendingFactor(value: f32);
            inst fn set_turnoverRate(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeReferenceVolume+BufferLayoutBuilder")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeReferenceVolume/BufferLayoutBuilder", feature = "UnityEngine+Rendering+ProbeReferenceVolume+BufferLayoutBuilder")]
    struct ProbeReferenceVolume_BufferLayoutBuilder {
        fields {
            pub _Offset: i32,
        }
        methods {
            inst fn AddBlock(blockSize: i32) -> i32;
            inst fn _ctor(initialOffset: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeReferenceVolume+Cell")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeReferenceVolume/Cell", feature = "UnityEngine+Rendering+ProbeReferenceVolume+Cell")]
    class ProbeReferenceVolume_Cell: __il::Il2CppObject {
        implements {
            crate::System::IComparable_1<__il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>>,
        }
        fields {
            pub desc: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellDesc>,
            pub data: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellData>,
            pub poolInfo: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellPoolInfo>,
            pub indexInfo: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellIndexInfo>,
            pub blendingInfo: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellBlendingInfo>,
            pub streamingInfo: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingInfo>,
            pub referenceCount: i32,
            pub loaded: bool,
            pub scenario0: crate::UnityEngine::Rendering::ProbeReferenceVolume_CellData_PerScenarioData,
            pub scenario1: crate::UnityEngine::Rendering::ProbeReferenceVolume_CellData_PerScenarioData,
            pub hasTwoScenarios: bool,
            pub debugProbes: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellInstancedDebugProbes>,
        }
        methods {
            inst fn Clear();
            inst fn CompareTo(other: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>) -> i32;
            ctor fn New();
            inst fn UpdateCellScenarioData(scenario0: __il::Gc<__il::Il2CppString>, scenario1: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeReferenceVolume+CellBlendingInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeReferenceVolume/CellBlendingInfo", feature = "UnityEngine+Rendering+ProbeReferenceVolume+CellBlendingInfo")]
    class ProbeReferenceVolume_CellBlendingInfo: __il::Il2CppObject {
        fields {
            pub chunkList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ProbeBrickPool_BrickChunkAlloc>>,
            pub blendingScore: f32,
            pub blendingFactor: f32,
            pub blending: bool,
        }
        methods {
            inst fn Clear();
            inst fn ForceReupload();
            inst fn IsUpToDate() -> bool;
            inst fn MarkUpToDate();
            ctor fn New();
            inst fn Prioritize();
            inst fn ShouldPrioritize() -> bool;
            inst fn ShouldReupload() -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeReferenceVolume+CellData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeReferenceVolume/CellData", feature = "UnityEngine+Rendering+ProbeReferenceVolume+CellData")]
    class ProbeReferenceVolume_CellData: __il::Il2CppObject {
        fields {
            pub validityNeighMaskData: crate::Unity::Collections::NativeArray_1<u8>,
            pub _skyOcclusionDataL0L1_k__BackingField: crate::Unity::Collections::NativeArray_1<u16>,
            pub _skyShadingDirectionIndices_k__BackingField: crate::Unity::Collections::NativeArray_1<u8>,
            pub scenarios: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::UnityEngine::Rendering::ProbeReferenceVolume_CellData_PerScenarioData>>,
            pub _bricks_k__BackingField: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::ProbeBrickIndex_Brick>,
            pub _probePositions_k__BackingField: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector3>,
            pub _touchupVolumeInteraction_k__BackingField: crate::Unity::Collections::NativeArray_1<f32>,
            pub _offsetVectors_k__BackingField: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector3>,
            pub _validity_k__BackingField: crate::Unity::Collections::NativeArray_1<f32>,
            pub _layer_k__BackingField: crate::Unity::Collections::NativeArray_1<u8>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+ProbeReferenceVolume+CellData+PerScenarioData")]
            pub PerScenarioData = crate::UnityEngine::Rendering::ProbeReferenceVolume_CellData_PerScenarioData;
        }
        methods {
            inst fn Cleanup(cleanScenarioList: bool);
            inst fn CleanupPerScenarioData(data: __il::ByRef<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellData_PerScenarioData>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_bricks() -> crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::ProbeBrickIndex_Brick>;
            inst fn get_layer() -> crate::Unity::Collections::NativeArray_1<u8>;
            inst fn get_offsetVectors() -> crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector3>;
            inst fn get_probePositions() -> crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector3>;
            inst fn get_skyOcclusionDataL0L1() -> crate::Unity::Collections::NativeArray_1<u16>;
            inst fn get_skyShadingDirectionIndices() -> crate::Unity::Collections::NativeArray_1<u8>;
            inst fn get_touchupVolumeInteraction() -> crate::Unity::Collections::NativeArray_1<f32>;
            inst fn get_validity() -> crate::Unity::Collections::NativeArray_1<f32>;
            inst fn set_bricks(value: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::ProbeBrickIndex_Brick>);
            inst fn set_layer(value: crate::Unity::Collections::NativeArray_1<u8>);
            inst fn set_offsetVectors(value: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector3>);
            inst fn set_probePositions(value: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector3>);
            inst fn set_skyOcclusionDataL0L1(value: crate::Unity::Collections::NativeArray_1<u16>);
            inst fn set_skyShadingDirectionIndices(value: crate::Unity::Collections::NativeArray_1<u8>);
            inst fn set_touchupVolumeInteraction(value: crate::Unity::Collections::NativeArray_1<f32>);
            inst fn set_validity(value: crate::Unity::Collections::NativeArray_1<f32>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeReferenceVolume+CellData+PerScenarioData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeReferenceVolume/CellData/PerScenarioData", feature = "UnityEngine+Rendering+ProbeReferenceVolume+CellData+PerScenarioData")]
    struct ProbeReferenceVolume_CellData_PerScenarioData {
        fields {
            pub shL0L1RxData: crate::Unity::Collections::NativeArray_1<u16>,
            pub shL1GL1RyData: crate::Unity::Collections::NativeArray_1<u8>,
            pub shL1BL1RzData: crate::Unity::Collections::NativeArray_1<u8>,
            pub shL2Data_0: crate::Unity::Collections::NativeArray_1<u8>,
            pub shL2Data_1: crate::Unity::Collections::NativeArray_1<u8>,
            pub shL2Data_2: crate::Unity::Collections::NativeArray_1<u8>,
            pub shL2Data_3: crate::Unity::Collections::NativeArray_1<u8>,
            pub probeOcclusion: crate::Unity::Collections::NativeArray_1<u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeReferenceVolume+CellDesc")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeReferenceVolume/CellDesc", feature = "UnityEngine+Rendering+ProbeReferenceVolume+CellDesc")]
    class ProbeReferenceVolume_CellDesc: __il::Il2CppObject {
        fields {
            pub position: crate::UnityEngine::Vector3Int,
            pub index: i32,
            pub probeCount: i32,
            pub minSubdiv: i32,
            pub indexChunkCount: i32,
            pub shChunkCount: i32,
            pub bricksCount: i32,
            pub indirectionEntryInfo: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::ProbeReferenceVolume_IndirectionEntryInfo>>,
        }
        methods {
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeReferenceVolume+CellIndexInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeReferenceVolume/CellIndexInfo", feature = "UnityEngine+Rendering+ProbeReferenceVolume+CellIndexInfo")]
    class ProbeReferenceVolume_CellIndexInfo: __il::Il2CppObject {
        fields {
            pub flatIndicesInGlobalIndirection: __il::Gc<__il::Il2CppArray<i32>>,
            pub updateInfo: crate::UnityEngine::Rendering::ProbeBrickIndex_CellIndexUpdateInfo,
            pub indexUpdated: bool,
            pub indirectionEntryInfo: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::ProbeReferenceVolume_IndirectionEntryInfo>>,
            pub indexChunkCount: i32,
        }
        methods {
            inst fn Clear();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeReferenceVolume+CellInstancedDebugProbes")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeReferenceVolume/CellInstancedDebugProbes", feature = "UnityEngine+Rendering+ProbeReferenceVolume+CellInstancedDebugProbes")]
    class ProbeReferenceVolume_CellInstancedDebugProbes: __il::Il2CppObject {
        fields {
            pub probeBuffers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>>>,
            pub offsetBuffers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>>>,
            pub props: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::MaterialPropertyBlock>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeReferenceVolume+CellPoolInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeReferenceVolume/CellPoolInfo", feature = "UnityEngine+Rendering+ProbeReferenceVolume+CellPoolInfo")]
    class ProbeReferenceVolume_CellPoolInfo: __il::Il2CppObject {
        fields {
            pub chunkList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ProbeBrickPool_BrickChunkAlloc>>,
            pub shChunkCount: i32,
        }
        methods {
            inst fn Clear();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeReferenceVolume+CellStreamingInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeReferenceVolume/CellStreamingInfo", feature = "UnityEngine+Rendering+ProbeReferenceVolume+CellStreamingInfo")]
    class ProbeReferenceVolume_CellStreamingInfo: __il::Il2CppObject {
        fields {
            pub request: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingRequest>,
            pub blendingRequest0: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingRequest>,
            pub blendingRequest1: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingRequest>,
            pub streamingScore: f32,
        }
        methods {
            inst fn Clear();
            inst fn IsBlendingStreaming() -> bool;
            inst fn IsStreaming() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeReferenceVolume+CellStreamingRequest")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeReferenceVolume/CellStreamingRequest", feature = "UnityEngine+Rendering+ProbeReferenceVolume+CellStreamingRequest")]
    class ProbeReferenceVolume_CellStreamingRequest: __il::Il2CppObject {
        fields {
            pub _cell_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>,
            pub _state_k__BackingField: crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingRequest_State,
            pub _scratchBuffer_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingScratchBuffer>,
            pub _scratchBufferLayout_k__BackingField: crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingScratchBufferLayout,
            pub _scenarioData_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeBakingSet_PerScenarioDataInfo>,
            pub _poolIndex_k__BackingField: i32,
            pub _streamSharedData_k__BackingField: bool,
            pub onStreamingComplete: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingRequest_OnStreamingCompleteDelegate>,
            pub cellDataStreamingRequest: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_DiskStreamingRequest>,
            pub cellOptionalDataStreamingRequest: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_DiskStreamingRequest>,
            pub cellSharedDataStreamingRequest: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_DiskStreamingRequest>,
            pub cellProbeOcclusionDataStreamingRequest: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_DiskStreamingRequest>,
            pub brickStreamingRequest: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_DiskStreamingRequest>,
            pub supportStreamingRequest: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_DiskStreamingRequest>,
            pub bytesWritten: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+ProbeReferenceVolume+CellStreamingRequest+OnStreamingCompleteDelegate")]
            pub OnStreamingCompleteDelegate = crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingRequest_OnStreamingCompleteDelegate;
            #[cfg(feature = "UnityEngine+Rendering+ProbeReferenceVolume+CellStreamingRequest+State")]
            pub State = crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingRequest_State;
        }
        methods {
            inst fn Cancel();
            inst fn Clear();
            inst fn Dispose();
            inst fn IsStreaming() -> bool;
            ctor fn New();
            inst fn Reset();
            inst fn UpdateRequestState(request: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_DiskStreamingRequest>, isComplete: __il::ByRefMut<bool>) -> bool;
            inst fn UpdateState();
            inst fn WaitAll();
            inst fn _ctor() = ".ctor";
            inst fn get_cell() -> __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>;
            inst fn get_poolIndex() -> i32;
            inst fn get_scenarioData() -> __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeBakingSet_PerScenarioDataInfo>;
            inst fn get_scratchBuffer() -> __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingScratchBuffer>;
            inst fn get_scratchBufferLayout() -> crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingScratchBufferLayout;
            inst fn get_state() -> crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingRequest_State;
            inst fn get_streamSharedData() -> bool;
            inst fn set_cell(value: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_Cell>);
            inst fn set_poolIndex(value: i32);
            inst fn set_scenarioData(value: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeBakingSet_PerScenarioDataInfo>);
            inst fn set_scratchBuffer(value: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingScratchBuffer>);
            inst fn set_scratchBufferLayout(value: crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingScratchBufferLayout);
            inst fn set_state(value: crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingRequest_State);
            inst fn set_streamSharedData(value: bool);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+ProbeReferenceVolume+CellStreamingRequest+OnStreamingCompleteDelegate"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeReferenceVolume/CellStreamingRequest/OnStreamingCompleteDelegate", feature = "UnityEngine+Rendering+ProbeReferenceVolume+CellStreamingRequest+OnStreamingCompleteDelegate")]
    class ProbeReferenceVolume_CellStreamingRequest_OnStreamingCompleteDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(request: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingRequest>, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(request: __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellStreamingRequest>, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+ProbeReferenceVolume+CellStreamingRequest+State"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeReferenceVolume/CellStreamingRequest/State")]
    enum ProbeReferenceVolume_CellStreamingRequest_State: i32 {
        Active = 1i32,
        Canceled = 2i32,
        Complete = 4i32,
        Invalid = 3i32,
        Pending = 0i32,
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+ProbeReferenceVolume+CellStreamingScratchBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeReferenceVolume/CellStreamingScratchBuffer", feature = "UnityEngine+Rendering+ProbeReferenceVolume+CellStreamingScratchBuffer")]
    class ProbeReferenceVolume_CellStreamingScratchBuffer: __il::Il2CppObject {
        fields {
            pub stagingBuffer: crate::Unity::Collections::NativeArray_1<u8>,
            pub _chunkCount_k__BackingField: i32,
            pub _chunkSize_k__BackingField: i32,
            pub m_CurrentBuffer: i32,
            pub m_GraphicsBuffers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GraphicsBuffer>>>,
        }
        methods {
            inst fn Dispose();
            ctor fn New(chunkCount: i32, chunkSize: i32, allocateGraphicsBuffers: bool);
            inst fn Swap();
            inst fn _ctor(chunkCount: i32, chunkSize: i32, allocateGraphicsBuffers: bool) = ".ctor";
            inst fn get_buffer() -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
            inst fn get_chunkCount() -> i32;
            inst fn get_chunkSize() -> i32;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+ProbeReferenceVolume+CellStreamingScratchBufferLayout"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeReferenceVolume/CellStreamingScratchBufferLayout", feature = "UnityEngine+Rendering+ProbeReferenceVolume+CellStreamingScratchBufferLayout")]
    struct ProbeReferenceVolume_CellStreamingScratchBufferLayout {
        fields {
            pub _SharedDestChunksOffset: i32,
            pub _L0L1rxOffset: i32,
            pub _L1GryOffset: i32,
            pub _L1BrzOffset: i32,
            pub _ValidityOffset: i32,
            pub _ProbeOcclusionOffset: i32,
            pub _SkyOcclusionOffset: i32,
            pub _SkyShadingDirectionOffset: i32,
            pub _L2_0Offset: i32,
            pub _L2_1Offset: i32,
            pub _L2_2Offset: i32,
            pub _L2_3Offset: i32,
            pub _L0Size: i32,
            pub _L0ProbeSize: i32,
            pub _L1Size: i32,
            pub _L1ProbeSize: i32,
            pub _ValiditySize: i32,
            pub _ValidityProbeSize: i32,
            pub _ProbeOcclusionSize: i32,
            pub _ProbeOcclusionProbeSize: i32,
            pub _SkyOcclusionSize: i32,
            pub _SkyOcclusionProbeSize: i32,
            pub _SkyShadingDirectionSize: i32,
            pub _SkyShadingDirectionProbeSize: i32,
            pub _L2Size: i32,
            pub _L2ProbeSize: i32,
            pub _ProbeCountInChunkLine: i32,
            pub _ProbeCountInChunkSlice: i32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeReferenceVolume+DiskStreamingRequest")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeReferenceVolume/DiskStreamingRequest", feature = "UnityEngine+Rendering+ProbeReferenceVolume+DiskStreamingRequest")]
    class ProbeReferenceVolume_DiskStreamingRequest: __il::Il2CppObject {
        fields {
            pub m_ReadHandle: crate::Unity::IO::LowLevel::Unsafe::ReadHandle,
            pub m_ReadCommandArray: crate::Unity::IO::LowLevel::Unsafe::ReadCommandArray,
            pub m_ReadCommandBuffer: crate::Unity::Collections::NativeArray_1<crate::Unity::IO::LowLevel::Unsafe::ReadCommand>,
            pub m_BytesWritten: i32,
        }
        methods {
            inst fn AddReadCommand(offset: i32, _cordl_size: i32, dest: __il::Gc<__il::Il2CppObject>);
            inst fn Cancel();
            inst fn Clear();
            inst fn Dispose();
            inst fn GetStatus() -> crate::Unity::IO::LowLevel::Unsafe::ReadStatus;
            ctor fn New(maxRequestCount: i32);
            inst fn RunCommands(file: crate::Unity::IO::LowLevel::Unsafe::FileHandle) -> i32;
            inst fn Wait();
            inst fn _ctor(maxRequestCount: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeReferenceVolume+ExtraDataActionInput")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeReferenceVolume/ExtraDataActionInput", feature = "UnityEngine+Rendering+ProbeReferenceVolume+ExtraDataActionInput")]
    struct ProbeReferenceVolume_ExtraDataActionInput, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeReferenceVolume+IndirectionEntryInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeReferenceVolume/IndirectionEntryInfo", feature = "UnityEngine+Rendering+ProbeReferenceVolume+IndirectionEntryInfo")]
    struct ProbeReferenceVolume_IndirectionEntryInfo {
        fields {
            pub positionInBricks: crate::UnityEngine::Vector3Int,
            pub minSubdiv: i32,
            pub minBrickPos: crate::UnityEngine::Vector3Int,
            pub maxBrickPosPlusOne: crate::UnityEngine::Vector3Int,
            pub hasMinMax: bool,
            pub hasOnlyBiggerBricks: bool,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeReferenceVolume+RefVolTransform")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeReferenceVolume/RefVolTransform", feature = "UnityEngine+Rendering+ProbeReferenceVolume+RefVolTransform")]
    struct ProbeReferenceVolume_RefVolTransform {
        fields {
            pub posWS: crate::UnityEngine::Vector3,
            pub rot: crate::UnityEngine::Quaternion,
            pub scale: f32,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+ProbeReferenceVolume+RenderFragmentationOverlayPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeReferenceVolume/RenderFragmentationOverlayPassData", feature = "UnityEngine+Rendering+ProbeReferenceVolume+RenderFragmentationOverlayPassData")]
    class ProbeReferenceVolume_RenderFragmentationOverlayPassData: __il::Il2CppObject {
        fields {
            pub debugFragmentationMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub debugOverlay: __il::Gc<crate::UnityEngine::Rendering::DebugOverlay>,
            pub chunkCount: i32,
            pub debugFragmentationData: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub colorBuffer: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub depthBuffer: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeReferenceVolume+RuntimeResources")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeReferenceVolume/RuntimeResources", feature = "UnityEngine+Rendering+ProbeReferenceVolume+RuntimeResources")]
    struct ProbeReferenceVolume_RuntimeResources {
        fields {
            pub index: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub cellIndices: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub L0_L1rx: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub L1_G_ry: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub L1_B_rz: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub L2_0: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub L2_1: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub L2_2: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub L2_3: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub ProbeOcclusion: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub Validity: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub SkyOcclusionL0L1: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub SkyShadingDirectionIndices: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub SkyPrecomputedDirections: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub QualityLeakReductionData: __il::Gc<crate::UnityEngine::ComputeBuffer>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeReferenceVolume+ShaderIDs")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeReferenceVolume/ShaderIDs", feature = "UnityEngine+Rendering+ProbeReferenceVolume+ShaderIDs")]
    class ProbeReferenceVolume_ShaderIDs: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeReferenceVolume+Volume")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeReferenceVolume/Volume", feature = "UnityEngine+Rendering+ProbeReferenceVolume+Volume")]
    struct ProbeReferenceVolume_Volume {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::ProbeReferenceVolume_Volume>,
        }
        fields {
            pub corner: crate::UnityEngine::Vector3,
            pub X: crate::UnityEngine::Vector3,
            pub Y: crate::UnityEngine::Vector3,
            pub Z: crate::UnityEngine::Vector3,
            pub maxSubdivisionMultiplier: f32,
            pub minSubdivisionMultiplier: f32,
        }
        methods {
            inst fn CalculateAABB() -> crate::UnityEngine::Bounds;
            inst fn CalculateCenterAndSize(center: __il::ByRefMut<crate::UnityEngine::Vector3>, _cordl_size: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn Equals(other: crate::UnityEngine::Rendering::ProbeReferenceVolume_Volume) -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn Transform(trs: crate::UnityEngine::Matrix4x4);
            inst fn _ctor_Bounds3(bounds: crate::UnityEngine::Bounds) = ".ctor";
            inst fn _ctor_Matrix4x4_f32_f32_0(trs: crate::UnityEngine::Matrix4x4, maxSubdivision: f32, minSubdivision: f32) = ".ctor";
            inst fn _ctor_ProbeReferenceVolume_Volume2(copy: crate::UnityEngine::Rendering::ProbeReferenceVolume_Volume) = ".ctor";
            inst fn _ctor_Vector3_Vector3_Vector3_Vector3_f32_f32_1(corner: crate::UnityEngine::Vector3, X: crate::UnityEngine::Vector3, Y: crate::UnityEngine::Vector3, Z: crate::UnityEngine::Vector3, maxSubdivision: f32, minSubdivision: f32) = ".ctor";
        }
    }
}
