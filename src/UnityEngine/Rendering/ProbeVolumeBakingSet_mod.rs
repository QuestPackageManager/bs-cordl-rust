use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolumeBakingSet")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumeBakingSet", feature = "UnityEngine+Rendering+ProbeVolumeBakingSet")]
    class ProbeVolumeBakingSet: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub singleSceneMode: bool,
            pub dialogNoProbeVolumeInSetShown: bool,
            pub settings: crate::UnityEngine::Rendering::ProbeVolumeBakingProcessSettings,
            pub m_SceneGUIDs: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub obsoleteScenesToNotBake: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub m_LightingScenarios: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub cellDescs: __il::Gc<crate::UnityEngine::Rendering::SerializedDictionary_2<i32, __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellDesc>>>,
            pub cellDataMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellData>>>,
            pub m_TotalIndexList: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub m_SerializedPerSceneCellList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ProbeVolumeBakingSet_SerializedPerSceneCellList>>,
            pub perSceneCellLists: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Collections::Generic::List_1<i32>>>>,
            pub cellSharedDataAsset: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeStreamableAsset>,
            pub scenarios: __il::Gc<crate::UnityEngine::Rendering::SerializedDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeBakingSet_PerScenarioDataInfo>>>,
            pub cellBricksDataAsset: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeStreamableAsset>,
            pub cellSupportDataAsset: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeStreamableAsset>,
            pub chunkSizeInBricks: i32,
            pub maxCellPosition: crate::UnityEngine::Vector3Int,
            pub minCellPosition: crate::UnityEngine::Vector3Int,
            pub globalBounds: crate::UnityEngine::Bounds,
            pub bakedSimplificationLevels: i32,
            pub bakedMinDistanceBetweenProbes: f32,
            pub bakedProbeOcclusion: bool,
            pub bakedSkyOcclusionValue: i32,
            pub bakedSkyShadingDirectionValue: i32,
            pub bakedProbeOffset: crate::UnityEngine::Vector3,
            pub bakedMaskCount: i32,
            pub bakedLayerMasks: crate::Unity::Mathematics::uint4,
            pub maxSHChunkCount: i32,
            pub L0ChunkSize: i32,
            pub L1ChunkSize: i32,
            pub L2TextureChunkSize: i32,
            pub ProbeOcclusionChunkSize: i32,
            pub sharedValidityMaskChunkSize: i32,
            pub sharedSkyOcclusionL0L1ChunkSize: i32,
            pub sharedSkyShadingDirectionIndicesChunkSize: i32,
            pub sharedDataChunkSize: i32,
            pub supportPositionChunkSize: i32,
            pub supportValidityChunkSize: i32,
            pub supportTouchupChunkSize: i32,
            pub supportLayerMaskChunkSize: i32,
            pub supportOffsetsChunkSize: i32,
            pub supportDataChunkSize: i32,
            pub lightingScenario: __il::Gc<__il::Il2CppString>,
            pub m_OtherScenario: __il::Gc<__il::Il2CppString>,
            pub m_ScenarioBlendingFactor: f32,
            pub m_ReadCommandArray: crate::Unity::IO::LowLevel::Unsafe::ReadCommandArray,
            pub m_ReadCommandBuffer: crate::Unity::Collections::NativeArray_1<crate::Unity::IO::LowLevel::Unsafe::ReadCommand>,
            pub m_ReadOperationScratchBuffers: __il::Gc<crate::System::Collections::Generic::Stack_1<crate::Unity::Collections::NativeArray_1<u8>>>,
            pub m_PrunedIndexList: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub m_PrunedScenarioIndexList: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub version: crate::UnityEngine::Rendering::ProbeVolumeBakingSet_Version,
            pub freezePlacement: bool,
            pub probeOffset: crate::UnityEngine::Vector3,
            pub simplificationLevels: i32,
            pub minDistanceBetweenProbes: f32,
            pub renderersLayerMask: crate::UnityEngine::LayerMask,
            pub minRendererVolumeSize: f32,
            pub skyOcclusion: bool,
            pub skyOcclusionBakingSamples: i32,
            pub skyOcclusionBakingBounces: i32,
            pub skyOcclusionAverageAlbedo: f32,
            pub skyOcclusionBackFaceCulling: bool,
            pub skyOcclusionShadingDirection: bool,
            pub useRenderingLayers: bool,
            pub renderingLayerMasks: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::ProbeVolumeBakingSet_ProbeLayerMask>>,
            pub m_HasSupportData: bool,
            pub m_SharedDataIsValid: bool,
            pub m_UseStreamingAsset: bool,
        }
        consts {
            k_MaxSkyOcclusionBakingSamples: i32 = 8192i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+ProbeVolumeBakingSet+CellCounts")]
            pub CellCounts = crate::UnityEngine::Rendering::ProbeVolumeBakingSet_CellCounts;
            #[cfg(feature = "UnityEngine+Rendering+ProbeVolumeBakingSet+PerScenarioDataInfo")]
            pub PerScenarioDataInfo = crate::UnityEngine::Rendering::ProbeVolumeBakingSet_PerScenarioDataInfo;
            #[cfg(feature = "UnityEngine+Rendering+ProbeVolumeBakingSet+ProbeLayerMask")]
            pub ProbeLayerMask = crate::UnityEngine::Rendering::ProbeVolumeBakingSet_ProbeLayerMask;
            #[cfg(feature = "UnityEngine+Rendering+ProbeVolumeBakingSet+SerializedPerSceneCellList")]
            pub SerializedPerSceneCellList = crate::UnityEngine::Rendering::ProbeVolumeBakingSet_SerializedPerSceneCellList;
            #[cfg(feature = "UnityEngine+Rendering+ProbeVolumeBakingSet+Version")]
            pub Version = crate::UnityEngine::Rendering::ProbeVolumeBakingSet_Version;
        }
        methods {
            static fn AlignUp16(count: i32) -> i32;
            inst fn BlendLightingScenario(otherScenario: __il::Gc<__il::Il2CppString>, blendingFactor: f32);
            inst fn CheckCompatibleCellLayout() -> bool;
            inst fn Cleanup();
            inst fn ComputeHasSupportData() -> bool;
            inst fn ComputeHasValidSharedData() -> bool;
            inst fn ComputeRegionMasks() -> crate::Unity::Mathematics::uint4;
            inst fn FileExists(path: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn GetBakingHashCode() -> i32;
            inst fn GetCellData(cellIndex: i32) -> __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellData>;
            inst fn GetCellDesc(cellIndex: i32) -> __il::Gc<crate::UnityEngine::Rendering::ProbeReferenceVolume_CellDesc>;
            static fn GetCellSizeInBricks(simplificationLevels: i32) -> i32;
            inst fn GetChunkGPUMemory(shBands: crate::UnityEngine::Rendering::ProbeVolumeSHBands) -> i32;
            static fn GetMaxSubdivision(simplificationLevels: i32) -> i32;
            static fn GetMinBrickSize(minDistanceBetweenProbes: f32) -> f32;
            inst fn GetSceneCellIndexList(sceneGUID: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::List_1<i32>>;
            inst fn GetSubArray<T>(input: crate::Unity::Collections::NativeArray_1<u8>, count: i32, offset: __il::ByRefMut<i32>) -> crate::Unity::Collections::NativeArray_1<T>;
            inst fn HasBakedData(scenario: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn HasSameSceneGUIDs(other: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeBakingSet>) -> bool;
            inst fn HasSupportData() -> bool;
            inst fn HasValidSharedData() -> bool;
            inst fn Initialize(useStreamingAsset: bool);
            inst fn LoadStreambleAssetData<T>(asset: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeStreamableAsset>, cellIndices: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) -> crate::Unity::Collections::NativeArray_1<T>;
            inst fn Migrate();
            ctor fn New();
            inst fn OnEnable();
            inst fn OnValidate();
            inst fn PruneCellIndexList(cellIndices: __il::Gc<crate::System::Collections::Generic::List_1<i32>>, prunedIndexList: __il::Gc<crate::System::Collections::Generic::List_1<i32>>);
            inst fn PruneCellIndexListForScenario(cellIndices: __il::Gc<crate::System::Collections::Generic::List_1<i32>>, scenarioData: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeBakingSet_PerScenarioDataInfo>, prunedIndexList: __il::Gc<crate::System::Collections::Generic::List_1<i32>>);
            inst fn ReleaseCell(cellIndex: i32);
            inst fn ReleaseStreamableAssetData<T>(buffer: crate::Unity::Collections::NativeArray_1<T>);
            inst fn RequestScratchBuffer(_cordl_size: i32) -> crate::Unity::Collections::NativeArray_1<u8>;
            inst fn ResolveAllCellData() -> bool;
            inst fn ResolveCellData(cellIndices: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) -> bool;
            inst fn ResolvePerScenarioCellData_List_1_0(cellIndices: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) -> bool = "ResolvePerScenarioCellData";
            inst fn ResolvePerScenarioCellData_NativeArray_1_NativeArray_1_NativeArray_1_Il2CppString_List_1_1(cellData: crate::Unity::Collections::NativeArray_1<u8>, cellOptionalData: crate::Unity::Collections::NativeArray_1<u8>, cellProbeOcclusionData: crate::Unity::Collections::NativeArray_1<u8>, scenario: __il::Gc<__il::Il2CppString>, cellIndices: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) -> bool = "ResolvePerScenarioCellData";
            inst fn ResolveSharedCellData_List_1_1(cellIndices: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) -> bool = "ResolveSharedCellData";
            inst fn ResolveSharedCellData_NativeArray_1_NativeArray_1_NativeArray_1_0(cellIndices: __il::Gc<crate::System::Collections::Generic::List_1<i32>>, bricksData: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::ProbeBrickIndex_Brick>, cellSharedData: crate::Unity::Collections::NativeArray_1<u8>, cellSupportData: crate::Unity::Collections::NativeArray_1<u8>) = "ResolveSharedCellData";
            inst fn SetActiveScenario(scenario: __il::Gc<__il::Il2CppString>, verbose: bool);
            inst fn UnityEngine_ISerializationCallbackReceiver_OnAfterDeserialize() = "UnityEngine.ISerializationCallbackReceiver.OnAfterDeserialize";
            inst fn UnityEngine_ISerializationCallbackReceiver_OnBeforeSerialize() = "UnityEngine.ISerializationCallbackReceiver.OnBeforeSerialize";
            inst fn _ctor() = ".ctor";
            inst fn get_bakedSkyOcclusion() -> bool;
            inst fn get_bakedSkyShadingDirection() -> bool;
            inst fn get_cellSizeInBricks() -> i32;
            inst fn get_cellSizeInMeters() -> f32;
            inst fn get_hasDilation() -> bool;
            inst fn get_lightingScenarios() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_maxSubdivision() -> i32;
            inst fn get_minBrickSize() -> f32;
            inst fn get_otherScenario() -> __il::Gc<__il::Il2CppString>;
            inst fn get_scenarioBlendingFactor() -> f32;
            inst fn get_sceneGUIDs() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>;
            inst fn set_bakedSkyOcclusion(value: bool);
            inst fn set_bakedSkyShadingDirection(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolumeBakingSet+CellCounts")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumeBakingSet/CellCounts", feature = "UnityEngine+Rendering+ProbeVolumeBakingSet+CellCounts")]
    struct ProbeVolumeBakingSet_CellCounts {
        fields {
            pub bricksCount: i32,
            pub chunksCount: i32,
        }
        methods {
            inst fn Add(o: crate::UnityEngine::Rendering::ProbeVolumeBakingSet_CellCounts);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolumeBakingSet+PerScenarioDataInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumeBakingSet/PerScenarioDataInfo", feature = "UnityEngine+Rendering+ProbeVolumeBakingSet+PerScenarioDataInfo")]
    class ProbeVolumeBakingSet_PerScenarioDataInfo: __il::Il2CppObject {
        fields {
            pub sceneHash: i32,
            pub cellDataAsset: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeStreamableAsset>,
            pub cellOptionalDataAsset: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeStreamableAsset>,
            pub cellProbeOcclusionDataAsset: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeStreamableAsset>,
            pub m_HasValidData: bool,
        }
        methods {
            inst fn ComputeHasValidData(shBands: crate::UnityEngine::Rendering::ProbeVolumeSHBands) -> bool;
            inst fn HasValidData(shBands: crate::UnityEngine::Rendering::ProbeVolumeSHBands) -> bool;
            inst fn Initialize(shBands: crate::UnityEngine::Rendering::ProbeVolumeSHBands);
            inst fn IsValid() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolumeBakingSet+ProbeLayerMask")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumeBakingSet/ProbeLayerMask", feature = "UnityEngine+Rendering+ProbeVolumeBakingSet+ProbeLayerMask")]
    struct ProbeVolumeBakingSet_ProbeLayerMask {
        fields {
            pub mask: crate::UnityEngine::RenderingLayerMask,
            pub name: __il::Gc<__il::Il2CppString>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+ProbeVolumeBakingSet+SerializedPerSceneCellList"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumeBakingSet/SerializedPerSceneCellList", feature = "UnityEngine+Rendering+ProbeVolumeBakingSet+SerializedPerSceneCellList")]
    struct ProbeVolumeBakingSet_SerializedPerSceneCellList {
        fields {
            pub sceneGUID: __il::Gc<__il::Il2CppString>,
            pub cellList: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolumeBakingSet+Version")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumeBakingSet/Version")]
    enum ProbeVolumeBakingSet_Version: i32 {
        AssetsAlwaysReferenced = 2i32,
        Initial = 0i32,
        RemoveProbeVolumeSceneData = 1i32,
    }
}
