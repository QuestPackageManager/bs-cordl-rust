use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRDeserialize")]
cordl_type! {
    #[il2cpp("", "OVRDeserialize", feature = "OVRDeserialize")]
    class OVRDeserialize: __il::Il2CppObject {
        types {
            #[cfg(feature = "OVRDeserialize+BoundaryVisibilityChangedData")]
            pub BoundaryVisibilityChangedData = crate::GlobalNamespace::OVRDeserialize_BoundaryVisibilityChangedData;
            #[cfg(feature = "OVRDeserialize+ColocationSessionAdvertisementCompleteData")]
            pub ColocationSessionAdvertisementCompleteData = crate::GlobalNamespace::OVRDeserialize_ColocationSessionAdvertisementCompleteData;
            #[cfg(feature = "OVRDeserialize+ColocationSessionDiscoveryCompleteData")]
            pub ColocationSessionDiscoveryCompleteData = crate::GlobalNamespace::OVRDeserialize_ColocationSessionDiscoveryCompleteData;
            #[cfg(feature = "OVRDeserialize+ColocationSessionDiscoveryResultData")]
            pub ColocationSessionDiscoveryResultData = crate::GlobalNamespace::OVRDeserialize_ColocationSessionDiscoveryResultData;
            #[cfg(feature = "OVRDeserialize+CreateDynamicObjectTrackerResultData")]
            pub CreateDynamicObjectTrackerResultData = crate::GlobalNamespace::OVRDeserialize_CreateDynamicObjectTrackerResultData;
            #[cfg(feature = "OVRDeserialize+DisplayRefreshRateChangedData")]
            pub DisplayRefreshRateChangedData = crate::GlobalNamespace::OVRDeserialize_DisplayRefreshRateChangedData;
            #[cfg(feature = "OVRDeserialize+PassthroughLayerResumedData")]
            pub PassthroughLayerResumedData = crate::GlobalNamespace::OVRDeserialize_PassthroughLayerResumedData;
            #[cfg(feature = "OVRDeserialize+SceneCaptureCompleteData")]
            pub SceneCaptureCompleteData = crate::GlobalNamespace::OVRDeserialize_SceneCaptureCompleteData;
            #[cfg(feature = "OVRDeserialize+SetDynamicObjectTrackedClassesResultData")]
            pub SetDynamicObjectTrackedClassesResultData = crate::GlobalNamespace::OVRDeserialize_SetDynamicObjectTrackedClassesResultData;
            #[cfg(feature = "OVRDeserialize+ShareSpacesToGroupsCompleteData")]
            pub ShareSpacesToGroupsCompleteData = crate::GlobalNamespace::OVRDeserialize_ShareSpacesToGroupsCompleteData;
            #[cfg(feature = "OVRDeserialize+SpaceDiscoveryCompleteData")]
            pub SpaceDiscoveryCompleteData = crate::GlobalNamespace::OVRDeserialize_SpaceDiscoveryCompleteData;
            #[cfg(feature = "OVRDeserialize+SpaceDiscoveryResultsData")]
            pub SpaceDiscoveryResultsData = crate::GlobalNamespace::OVRDeserialize_SpaceDiscoveryResultsData;
            #[cfg(feature = "OVRDeserialize+SpaceEraseCompleteData")]
            pub SpaceEraseCompleteData = crate::GlobalNamespace::OVRDeserialize_SpaceEraseCompleteData;
            #[cfg(feature = "OVRDeserialize+SpaceListSaveResultData")]
            pub SpaceListSaveResultData = crate::GlobalNamespace::OVRDeserialize_SpaceListSaveResultData;
            #[cfg(feature = "OVRDeserialize+SpaceQueryCompleteData")]
            pub SpaceQueryCompleteData = crate::GlobalNamespace::OVRDeserialize_SpaceQueryCompleteData;
            #[cfg(feature = "OVRDeserialize+SpaceQueryResultsData")]
            pub SpaceQueryResultsData = crate::GlobalNamespace::OVRDeserialize_SpaceQueryResultsData;
            #[cfg(feature = "OVRDeserialize+SpaceSaveCompleteData")]
            pub SpaceSaveCompleteData = crate::GlobalNamespace::OVRDeserialize_SpaceSaveCompleteData;
            #[cfg(feature = "OVRDeserialize+SpaceSetComponentStatusCompleteData")]
            pub SpaceSetComponentStatusCompleteData = crate::GlobalNamespace::OVRDeserialize_SpaceSetComponentStatusCompleteData;
            #[cfg(feature = "OVRDeserialize+SpaceShareResultData")]
            pub SpaceShareResultData = crate::GlobalNamespace::OVRDeserialize_SpaceShareResultData;
            #[cfg(feature = "OVRDeserialize+SpacesEraseResultData")]
            pub SpacesEraseResultData = crate::GlobalNamespace::OVRDeserialize_SpacesEraseResultData;
            #[cfg(feature = "OVRDeserialize+SpacesSaveResultData")]
            pub SpacesSaveResultData = crate::GlobalNamespace::OVRDeserialize_SpacesSaveResultData;
            #[cfg(feature = "OVRDeserialize+SpatialAnchorCreateCompleteData")]
            pub SpatialAnchorCreateCompleteData = crate::GlobalNamespace::OVRDeserialize_SpatialAnchorCreateCompleteData;
            #[cfg(feature = "OVRDeserialize+StartColocationSessionAdvertisementCompleteData")]
            pub StartColocationSessionAdvertisementCompleteData = crate::GlobalNamespace::OVRDeserialize_StartColocationSessionAdvertisementCompleteData;
            #[cfg(feature = "OVRDeserialize+StartColocationSessionDiscoveryCompleteData")]
            pub StartColocationSessionDiscoveryCompleteData = crate::GlobalNamespace::OVRDeserialize_StartColocationSessionDiscoveryCompleteData;
            #[cfg(feature = "OVRDeserialize+StopColocationSessionAdvertisementCompleteData")]
            pub StopColocationSessionAdvertisementCompleteData = crate::GlobalNamespace::OVRDeserialize_StopColocationSessionAdvertisementCompleteData;
            #[cfg(feature = "OVRDeserialize+StopColocationSessionDiscoveryCompleteData")]
            pub StopColocationSessionDiscoveryCompleteData = crate::GlobalNamespace::OVRDeserialize_StopColocationSessionDiscoveryCompleteData;
        }
        methods {
            static fn ByteArrayToStructure<T>(bytes: __il::Gc<__il::Il2CppArray<u8>>) -> T;
            static fn MarshalEntireStructAs<T>(eventDataBuffer: crate::GlobalNamespace::OVRPlugin_EventDataBuffer, allocator: crate::Unity::Collections::Allocator) -> T;
        }
    }
}
#[cfg(feature = "cordl_class_OVRDeserialize+BoundaryVisibilityChangedData")]
cordl_type! {
    #[il2cpp("", "OVRDeserialize/BoundaryVisibilityChangedData", feature = "OVRDeserialize+BoundaryVisibilityChangedData")]
    struct OVRDeserialize_BoundaryVisibilityChangedData {
        fields {
            pub BoundaryVisibility: crate::GlobalNamespace::OVRPlugin_BoundaryVisibility,
        }
    }
}
#[cfg(feature = "cordl_class_OVRDeserialize+ColocationSessionAdvertisementCompleteData")]
cordl_type! {
    #[il2cpp("", "OVRDeserialize/ColocationSessionAdvertisementCompleteData", feature = "OVRDeserialize+ColocationSessionAdvertisementCompleteData")]
    struct OVRDeserialize_ColocationSessionAdvertisementCompleteData {
        fields {
            pub EventType: crate::GlobalNamespace::OVRPlugin_EventType,
            pub RequestId: u64,
            pub Result: crate::GlobalNamespace::OVRPlugin_Result,
        }
    }
}
#[cfg(feature = "cordl_class_OVRDeserialize+ColocationSessionDiscoveryCompleteData")]
cordl_type! {
    #[il2cpp("", "OVRDeserialize/ColocationSessionDiscoveryCompleteData", feature = "OVRDeserialize+ColocationSessionDiscoveryCompleteData")]
    struct OVRDeserialize_ColocationSessionDiscoveryCompleteData {
        fields {
            pub EventType: crate::GlobalNamespace::OVRPlugin_EventType,
            pub RequestId: u64,
            pub Result: crate::GlobalNamespace::OVRPlugin_Result,
        }
    }
}
#[cfg(feature = "cordl_class_OVRDeserialize+ColocationSessionDiscoveryResultData")]
cordl_type! {
    #[il2cpp("", "OVRDeserialize/ColocationSessionDiscoveryResultData", feature = "OVRDeserialize+ColocationSessionDiscoveryResultData")]
    struct OVRDeserialize_ColocationSessionDiscoveryResultData {
        fields {
            pub EventType: crate::GlobalNamespace::OVRPlugin_EventType,
            pub RequestId: u64,
            pub AdvertisementUuid: crate::System::Guid,
            pub AdvertisementMetadataCount: u32,
            pub AdvertisementMetadata: crate::GlobalNamespace::OVRDeserialize_ColocationSessionDiscoveryResultData__AdvertisementMetadata_e__FixedBuffer,
        }
        types {
            #[cfg(feature = "OVRDeserialize+ColocationSessionDiscoveryResultData+_AdvertisementMetadata_e__FixedBuffer")]
            pub _AdvertisementMetadata_e__FixedBuffer = crate::GlobalNamespace::OVRDeserialize_ColocationSessionDiscoveryResultData__AdvertisementMetadata_e__FixedBuffer;
        }
    }
}
#[cfg(
    feature = "cordl_class_OVRDeserialize+ColocationSessionDiscoveryResultData+_AdvertisementMetadata_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("", "OVRDeserialize/ColocationSessionDiscoveryResultData/<AdvertisementMetadata>e__FixedBuffer", feature = "OVRDeserialize+ColocationSessionDiscoveryResultData+_AdvertisementMetadata_e__FixedBuffer")]
    struct OVRDeserialize_ColocationSessionDiscoveryResultData__AdvertisementMetadata_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u8,
            __cordl_padding: crate::__cordl::Padding<1023, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_OVRDeserialize+CreateDynamicObjectTrackerResultData")]
cordl_type! {
    #[il2cpp("", "OVRDeserialize/CreateDynamicObjectTrackerResultData", feature = "OVRDeserialize+CreateDynamicObjectTrackerResultData")]
    struct OVRDeserialize_CreateDynamicObjectTrackerResultData {
        fields {
            pub EventType: crate::GlobalNamespace::OVRPlugin_EventType,
            pub Tracker: u64,
            pub Result: crate::GlobalNamespace::OVRPlugin_Result,
        }
    }
}
#[cfg(feature = "cordl_class_OVRDeserialize+DisplayRefreshRateChangedData")]
cordl_type! {
    #[il2cpp("", "OVRDeserialize/DisplayRefreshRateChangedData", feature = "OVRDeserialize+DisplayRefreshRateChangedData")]
    struct OVRDeserialize_DisplayRefreshRateChangedData {
        fields {
            pub FromRefreshRate: f32,
            pub ToRefreshRate: f32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRDeserialize+PassthroughLayerResumedData")]
cordl_type! {
    #[il2cpp("", "OVRDeserialize/PassthroughLayerResumedData", feature = "OVRDeserialize+PassthroughLayerResumedData")]
    struct OVRDeserialize_PassthroughLayerResumedData {
        fields {
            pub LayerId: i32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRDeserialize+SceneCaptureCompleteData")]
cordl_type! {
    #[il2cpp("", "OVRDeserialize/SceneCaptureCompleteData", feature = "OVRDeserialize+SceneCaptureCompleteData")]
    struct OVRDeserialize_SceneCaptureCompleteData {
        fields {
            pub RequestId: u64,
            pub Result: i32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRDeserialize+SetDynamicObjectTrackedClassesResultData")]
cordl_type! {
    #[il2cpp("", "OVRDeserialize/SetDynamicObjectTrackedClassesResultData", feature = "OVRDeserialize+SetDynamicObjectTrackedClassesResultData")]
    struct OVRDeserialize_SetDynamicObjectTrackedClassesResultData {
        fields {
            pub EventType: crate::GlobalNamespace::OVRPlugin_EventType,
            pub Tracker: u64,
            pub Result: crate::GlobalNamespace::OVRPlugin_Result,
        }
    }
}
#[cfg(feature = "cordl_class_OVRDeserialize+ShareSpacesToGroupsCompleteData")]
cordl_type! {
    #[il2cpp("", "OVRDeserialize/ShareSpacesToGroupsCompleteData", feature = "OVRDeserialize+ShareSpacesToGroupsCompleteData")]
    struct OVRDeserialize_ShareSpacesToGroupsCompleteData {
        fields {
            pub EventType: crate::GlobalNamespace::OVRPlugin_EventType,
            pub RequestId: u64,
            pub Result: crate::GlobalNamespace::OVRPlugin_Result,
        }
    }
}
#[cfg(feature = "cordl_class_OVRDeserialize+SpaceDiscoveryCompleteData")]
cordl_type! {
    #[il2cpp("", "OVRDeserialize/SpaceDiscoveryCompleteData", feature = "OVRDeserialize+SpaceDiscoveryCompleteData")]
    struct OVRDeserialize_SpaceDiscoveryCompleteData {
        fields {
            pub RequestId: u64,
            pub Result: i32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRDeserialize+SpaceDiscoveryResultsData")]
cordl_type! {
    #[il2cpp("", "OVRDeserialize/SpaceDiscoveryResultsData", feature = "OVRDeserialize+SpaceDiscoveryResultsData")]
    struct OVRDeserialize_SpaceDiscoveryResultsData {
        fields {
            pub RequestId: u64,
        }
    }
}
#[cfg(feature = "cordl_class_OVRDeserialize+SpaceEraseCompleteData")]
cordl_type! {
    #[il2cpp("", "OVRDeserialize/SpaceEraseCompleteData", feature = "OVRDeserialize+SpaceEraseCompleteData")]
    struct OVRDeserialize_SpaceEraseCompleteData {
        fields {
            pub RequestId: u64,
            pub Result: i32,
            pub Uuid: crate::System::Guid,
            pub Location: crate::GlobalNamespace::OVRPlugin_SpaceStorageLocation,
        }
    }
}
#[cfg(feature = "cordl_class_OVRDeserialize+SpaceListSaveResultData")]
cordl_type! {
    #[il2cpp("", "OVRDeserialize/SpaceListSaveResultData", feature = "OVRDeserialize+SpaceListSaveResultData")]
    struct OVRDeserialize_SpaceListSaveResultData {
        fields {
            pub RequestId: u64,
            pub Result: i32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRDeserialize+SpaceQueryCompleteData")]
cordl_type! {
    #[il2cpp("", "OVRDeserialize/SpaceQueryCompleteData", feature = "OVRDeserialize+SpaceQueryCompleteData")]
    struct OVRDeserialize_SpaceQueryCompleteData {
        fields {
            pub RequestId: u64,
            pub Result: i32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRDeserialize+SpaceQueryResultsData")]
cordl_type! {
    #[il2cpp("", "OVRDeserialize/SpaceQueryResultsData", feature = "OVRDeserialize+SpaceQueryResultsData")]
    struct OVRDeserialize_SpaceQueryResultsData {
        fields {
            pub RequestId: u64,
        }
    }
}
#[cfg(feature = "cordl_class_OVRDeserialize+SpaceSaveCompleteData")]
cordl_type! {
    #[il2cpp("", "OVRDeserialize/SpaceSaveCompleteData", feature = "OVRDeserialize+SpaceSaveCompleteData")]
    struct OVRDeserialize_SpaceSaveCompleteData {
        fields {
            pub RequestId: u64,
            pub Space: u64,
            pub Result: i32,
            pub Uuid: crate::System::Guid,
        }
    }
}
#[cfg(feature = "cordl_class_OVRDeserialize+SpaceSetComponentStatusCompleteData")]
cordl_type! {
    #[il2cpp("", "OVRDeserialize/SpaceSetComponentStatusCompleteData", feature = "OVRDeserialize+SpaceSetComponentStatusCompleteData")]
    struct OVRDeserialize_SpaceSetComponentStatusCompleteData {
        fields {
            pub RequestId: u64,
            pub Result: i32,
            pub Space: u64,
            pub Uuid: crate::System::Guid,
            pub ComponentType: crate::GlobalNamespace::OVRPlugin_SpaceComponentType,
            pub Enabled: i32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRDeserialize+SpaceShareResultData")]
cordl_type! {
    #[il2cpp("", "OVRDeserialize/SpaceShareResultData", feature = "OVRDeserialize+SpaceShareResultData")]
    struct OVRDeserialize_SpaceShareResultData {
        fields {
            pub RequestId: u64,
            pub Result: i32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRDeserialize+SpacesEraseResultData")]
cordl_type! {
    #[il2cpp("", "OVRDeserialize/SpacesEraseResultData", feature = "OVRDeserialize+SpacesEraseResultData")]
    struct OVRDeserialize_SpacesEraseResultData {
        fields {
            pub RequestId: u64,
            pub Result: crate::GlobalNamespace::OVRAnchor_EraseResult,
        }
    }
}
#[cfg(feature = "cordl_class_OVRDeserialize+SpacesSaveResultData")]
cordl_type! {
    #[il2cpp("", "OVRDeserialize/SpacesSaveResultData", feature = "OVRDeserialize+SpacesSaveResultData")]
    struct OVRDeserialize_SpacesSaveResultData {
        fields {
            pub RequestId: u64,
            pub Result: crate::GlobalNamespace::OVRAnchor_SaveResult,
        }
    }
}
#[cfg(feature = "cordl_class_OVRDeserialize+SpatialAnchorCreateCompleteData")]
cordl_type! {
    #[il2cpp("", "OVRDeserialize/SpatialAnchorCreateCompleteData", feature = "OVRDeserialize+SpatialAnchorCreateCompleteData")]
    struct OVRDeserialize_SpatialAnchorCreateCompleteData {
        fields {
            pub RequestId: u64,
            pub Result: i32,
            pub Space: u64,
            pub Uuid: crate::System::Guid,
        }
    }
}
#[cfg(feature = "cordl_class_OVRDeserialize+StartColocationSessionAdvertisementCompleteData")]
cordl_type! {
    #[il2cpp("", "OVRDeserialize/StartColocationSessionAdvertisementCompleteData", feature = "OVRDeserialize+StartColocationSessionAdvertisementCompleteData")]
    struct OVRDeserialize_StartColocationSessionAdvertisementCompleteData {
        fields {
            pub EventType: crate::GlobalNamespace::OVRPlugin_EventType,
            pub RequestId: u64,
            pub Result: crate::GlobalNamespace::OVRPlugin_Result,
            pub AdvertisementUuid: crate::System::Guid,
        }
    }
}
#[cfg(feature = "cordl_class_OVRDeserialize+StartColocationSessionDiscoveryCompleteData")]
cordl_type! {
    #[il2cpp("", "OVRDeserialize/StartColocationSessionDiscoveryCompleteData", feature = "OVRDeserialize+StartColocationSessionDiscoveryCompleteData")]
    struct OVRDeserialize_StartColocationSessionDiscoveryCompleteData {
        fields {
            pub EventType: crate::GlobalNamespace::OVRPlugin_EventType,
            pub RequestId: u64,
            pub Result: crate::GlobalNamespace::OVRPlugin_Result,
        }
    }
}
#[cfg(feature = "cordl_class_OVRDeserialize+StopColocationSessionAdvertisementCompleteData")]
cordl_type! {
    #[il2cpp("", "OVRDeserialize/StopColocationSessionAdvertisementCompleteData", feature = "OVRDeserialize+StopColocationSessionAdvertisementCompleteData")]
    struct OVRDeserialize_StopColocationSessionAdvertisementCompleteData {
        fields {
            pub EventType: crate::GlobalNamespace::OVRPlugin_EventType,
            pub RequestId: u64,
            pub Result: crate::GlobalNamespace::OVRPlugin_Result,
        }
    }
}
#[cfg(feature = "cordl_class_OVRDeserialize+StopColocationSessionDiscoveryCompleteData")]
cordl_type! {
    #[il2cpp("", "OVRDeserialize/StopColocationSessionDiscoveryCompleteData", feature = "OVRDeserialize+StopColocationSessionDiscoveryCompleteData")]
    struct OVRDeserialize_StopColocationSessionDiscoveryCompleteData {
        fields {
            pub EventType: crate::GlobalNamespace::OVRPlugin_EventType,
            pub RequestId: u64,
            pub Result: crate::GlobalNamespace::OVRPlugin_Result,
        }
    }
}
