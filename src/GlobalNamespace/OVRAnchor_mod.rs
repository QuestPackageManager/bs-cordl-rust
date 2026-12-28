use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRAnchor")]
cordl_type! {
    #[il2cpp("", "OVRAnchor", feature = "OVRAnchor")]
    struct OVRAnchor {
        implements {
            crate::System::IDisposable,
            crate::System::IEquatable_1<crate::GlobalNamespace::OVRAnchor>,
        }
        fields {
            pub _Handle_k__BackingField: u64,
            pub _Uuid_k__BackingField: crate::System::Guid,
        }
        types {
            #[cfg(feature = "OVRAnchor+ConfigureTrackerResult")]
            pub ConfigureTrackerResult = crate::GlobalNamespace::OVRAnchor_ConfigureTrackerResult;
            #[cfg(feature = "OVRAnchor+DeferredKey")]
            pub DeferredKey = crate::GlobalNamespace::OVRAnchor_DeferredKey;
            #[cfg(feature = "OVRAnchor+DeferredValue")]
            pub DeferredValue = crate::GlobalNamespace::OVRAnchor_DeferredValue;
            #[cfg(feature = "OVRAnchor+EraseResult")]
            pub EraseResult = crate::GlobalNamespace::OVRAnchor_EraseResult;
            #[cfg(feature = "OVRAnchor+FetchOptions")]
            pub FetchOptions = crate::GlobalNamespace::OVRAnchor_FetchOptions;
            #[cfg(feature = "OVRAnchor+FetchResult")]
            pub FetchResult = crate::GlobalNamespace::OVRAnchor_FetchResult;
            #[cfg(feature = "OVRAnchor+FetchTaskData")]
            pub FetchTaskData = crate::GlobalNamespace::OVRAnchor_FetchTaskData;
            #[cfg(feature = "OVRAnchor+FilterUnion")]
            pub FilterUnion = crate::GlobalNamespace::OVRAnchor_FilterUnion;
            #[cfg(feature = "OVRAnchor+SaveResult")]
            pub SaveResult = crate::GlobalNamespace::OVRAnchor_SaveResult;
            #[cfg(feature = "OVRAnchor+ShareResult")]
            pub ShareResult = crate::GlobalNamespace::OVRAnchor_ShareResult;
            #[cfg(feature = "OVRAnchor+Telemetry")]
            pub Telemetry = crate::GlobalNamespace::OVRAnchor_Telemetry;
            #[cfg(feature = "OVRAnchor+TrackableType")]
            pub TrackableType = crate::GlobalNamespace::OVRAnchor_TrackableType;
            #[cfg(feature = "OVRAnchor+Tracker")]
            pub Tracker = crate::GlobalNamespace::OVRAnchor_Tracker;
            #[cfg(feature = "OVRAnchor+TrackerConfiguration")]
            pub TrackerConfiguration = crate::GlobalNamespace::OVRAnchor_TrackerConfiguration;
            #[cfg(feature = "OVRAnchor+__FetchTrackablesAsync_g__QuerySingleComponentAsync_18_0_d")]
            pub __FetchTrackablesAsync_g__QuerySingleComponentAsync_18_0_d = crate::GlobalNamespace::OVRAnchor___FetchTrackablesAsync_g__QuerySingleComponentAsync_18_0_d;
        }
        methods {
            static fn CreateDeferredSpaceComponentStatusTask(space: u64, componentType: crate::GlobalNamespace::OVRPlugin_SpaceComponentType, enabledDesired: bool, timeout: f64) -> crate::GlobalNamespace::OVRTask_1<bool>;
            static fn CreateSpatialAnchorAsync_Pose0(trackingSpacePose: crate::UnityEngine::Pose) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRAnchor> = "CreateSpatialAnchorAsync";
            static fn CreateSpatialAnchorAsync_Transform_Camera1(transform: __il::Gc<crate::UnityEngine::Transform>, centerEyeCamera: __il::Gc<crate::UnityEngine::Camera>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRAnchor> = "CreateSpatialAnchorAsync";
            inst fn Dispose();
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_OVRAnchor0(other: crate::GlobalNamespace::OVRAnchor) -> bool = "Equals";
            inst fn EraseAsync_0() -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRAnchor_EraseResult>> = "EraseAsync";
            static fn EraseAsync_IEnumerable_1_IEnumerable_1_1(anchors: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::GlobalNamespace::OVRAnchor>>, uuids: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Guid>>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRAnchor_EraseResult>> = "EraseAsync";
            static fn EraseSpace(space: u64, location: crate::GlobalNamespace::OVRPlugin_SpaceStorageLocation, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn EraseSpacesAsync(spaces: crate::System::ReadOnlySpan_1<u64>, uuids: crate::System::ReadOnlySpan_1<crate::System::Guid>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRAnchor_EraseResult>>;
            static fn FetchAnchors(anchors: __il::Gc<crate::System::Collections::Generic::IList_1<crate::GlobalNamespace::OVRAnchor>>, queryInfo: crate::GlobalNamespace::OVRPlugin_SpaceQueryInfo2) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRPlugin_Result>;
            static fn FetchAnchorsAsync_IEnumerable_1_IList_1_OVRSpace_StorageLocation_f64_1(uuids: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Guid>>, anchors: __il::Gc<crate::System::Collections::Generic::IList_1<crate::GlobalNamespace::OVRAnchor>>, location: crate::GlobalNamespace::OVRSpace_StorageLocation, timeout: f64) -> crate::GlobalNamespace::OVRTask_1<bool> = "FetchAnchorsAsync";
            static fn FetchAnchorsAsync_IList_1_OVRSpace_StorageLocation_i32_f64_0<T>(anchors: __il::Gc<crate::System::Collections::Generic::IList_1<crate::GlobalNamespace::OVRAnchor>>, location: crate::GlobalNamespace::OVRSpace_StorageLocation, maxResults: i32, timeout: f64) -> crate::GlobalNamespace::OVRTask_1<bool> = "FetchAnchorsAsync";
            static fn FetchAnchorsAsync_List_1_OVRAnchor_FetchOptions_Action_2_3(anchors: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>, options: crate::GlobalNamespace::OVRAnchor_FetchOptions, incrementalResultsCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>, i32>>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_2<__il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>, crate::GlobalNamespace::OVRAnchor_FetchResult>> = "FetchAnchorsAsync";
            static fn FetchAnchorsAsync_OVRPlugin_SpaceComponentType_IList_1_OVRSpace_StorageLocation_i32_f64_2(_cordl_type: crate::GlobalNamespace::OVRPlugin_SpaceComponentType, anchors: __il::Gc<crate::System::Collections::Generic::IList_1<crate::GlobalNamespace::OVRAnchor>>, location: crate::GlobalNamespace::OVRSpace_StorageLocation, maxResults: i32, timeout: f64) -> crate::GlobalNamespace::OVRTask_1<bool> = "FetchAnchorsAsync";
            static fn FetchSharedAnchorsAsync_IEnumerable_1_List_1_1(groupUuid: crate::System::Guid, allowedAnchorUuids: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Guid>>, anchors: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_2<__il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>, crate::GlobalNamespace::OVRAnchor_FetchResult>> = "FetchSharedAnchorsAsync";
            static fn FetchSharedAnchorsAsync_List_1_0(groupUuid: crate::System::Guid, anchors: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_2<__il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>, crate::GlobalNamespace::OVRAnchor_FetchResult>> = "FetchSharedAnchorsAsync";
            static fn FetchTrackablesAsync(anchors: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>, trackableTypes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::GlobalNamespace::OVRAnchor_TrackableType>>, incrementalResultsCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>, i32>>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_2<__il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>, crate::GlobalNamespace::OVRAnchor_FetchResult>>;
            inst fn GetComponent<T>() -> T;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetRequiredComponents(trackableTypes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::GlobalNamespace::OVRAnchor_TrackableType>>, trackableTypesOut: __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::GlobalNamespace::OVRAnchor_TrackableType>>, requiredComponentsOut: __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::GlobalNamespace::OVRPlugin_SpaceComponentType>>);
            inst fn GetSupportedComponents(components: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRPlugin_SpaceComponentType>>) -> bool;
            inst fn GetTrackableType() -> crate::GlobalNamespace::OVRAnchor_TrackableType;
            static fn Init();
            static fn OnEraseSpacesResult(eventData: crate::GlobalNamespace::OVRDeserialize_SpacesEraseResultData);
            static fn OnSaveSpacesResult(eventData: crate::GlobalNamespace::OVRDeserialize_SpacesSaveResultData);
            static fn OnShareAnchorsToGroupsComplete(requestId: u64, result: crate::GlobalNamespace::OVRPlugin_Result);
            static fn OnSpaceDiscoveryComplete(data: crate::GlobalNamespace::OVRDeserialize_SpaceDiscoveryCompleteData);
            static fn OnSpaceDiscoveryResultsAvailable(data: crate::GlobalNamespace::OVRDeserialize_SpaceDiscoveryResultsData);
            static fn OnSpaceEraseComplete(eventData: crate::GlobalNamespace::OVRDeserialize_SpaceEraseCompleteData);
            static fn OnSpaceListSaveResult(eventData: crate::GlobalNamespace::OVRDeserialize_SpaceListSaveResultData);
            static fn OnSpaceQueryComplete(data: crate::GlobalNamespace::OVRDeserialize_SpaceQueryCompleteData);
            static fn OnSpaceSetComponentStatusComplete(eventData: crate::GlobalNamespace::OVRDeserialize_SpaceSetComponentStatusCompleteData);
            inst fn SaveAsync_0() -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRAnchor_SaveResult>> = "SaveAsync";
            static fn SaveAsync_IEnumerable_1_1(anchors: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::GlobalNamespace::OVRAnchor>>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRAnchor_SaveResult>> = "SaveAsync";
            static fn SaveSpaceList(spaces: __il::Gc<__il::Il2CppObject>, numSpaces: u32, location: crate::GlobalNamespace::OVRPlugin_SpaceStorageLocation, requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn SaveSpacesAsync(spaces: crate::System::ReadOnlySpan_1<u64>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRAnchor_SaveResult>>;
            static fn ShareAsyncInternal(anchors: crate::System::ReadOnlySpan_1<u64>, groupUuids: crate::System::ReadOnlySpan_1<crate::System::Guid>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRAnchor_ShareResult>>;
            inst fn ShareAsync_Guid2(groupUuid: crate::System::Guid) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRAnchor_ShareResult>> = "ShareAsync";
            inst fn ShareAsync_IEnumerable_1_0(users: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::GlobalNamespace::OVRSpaceUser>>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRAnchor_ShareResult>> = "ShareAsync";
            static fn ShareAsync_IEnumerable_1_Guid3(anchors: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::GlobalNamespace::OVRAnchor>>, groupUuid: crate::System::Guid) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRAnchor_ShareResult>> = "ShareAsync";
            static fn ShareAsync_IEnumerable_1_IEnumerable_1_1(anchors: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::GlobalNamespace::OVRAnchor>>, users: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::GlobalNamespace::OVRSpaceUser>>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRAnchor_ShareResult>> = "ShareAsync";
            static fn ShareSpacesAsync(spaces: crate::System::ReadOnlySpan_1<u64>, users: crate::System::ReadOnlySpan_1<u64>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRAnchor_ShareResult>>;
            inst fn SupportsComponent<T>() -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TryGetComponent<T>(component: __il::ByRefMut<T>) -> bool;
            static fn _FetchTrackablesAsync_g__DoesComponentMatchTrackableType_18_1(trackableTypes: __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::GlobalNamespace::OVRAnchor_TrackableType>>, anchor: crate::GlobalNamespace::OVRAnchor, componentType: crate::GlobalNamespace::OVRPlugin_SpaceComponentType) -> bool = "<FetchTrackablesAsync>g__DoesComponentMatchTrackableType|18_1";
            static fn _FetchTrackablesAsync_g__QuerySingleComponentAsync_18_0(anchors: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>, trackableTypes: __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::GlobalNamespace::OVRAnchor_TrackableType>>, componentType: crate::GlobalNamespace::OVRPlugin_SpaceComponentType, incrementalResultsCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>, i32>>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRPlugin_Result> = "<FetchTrackablesAsync>g__QuerySingleComponentAsync|18_0";
            inst fn _ctor(handle: u64, uuid: crate::System::Guid) = ".ctor";
            inst fn get_Handle() -> u64;
            inst fn get_Uuid() -> crate::System::Guid;
            static fn op_Equality(lhs: crate::GlobalNamespace::OVRAnchor, rhs: crate::GlobalNamespace::OVRAnchor) -> bool;
            static fn op_Inequality(lhs: crate::GlobalNamespace::OVRAnchor, rhs: crate::GlobalNamespace::OVRAnchor) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRAnchor+ConfigureTrackerResult")]
cordl_type! {
    #[il2cpp("", "OVRAnchor/ConfigureTrackerResult")]
    enum OVRAnchor_ConfigureTrackerResult: i32 {
        Success = 0i32,
        Invalid = -1008i32,
        NotSupported = -1004i32,
        Failure = -1000i32,
    }
}
#[cfg(feature = "cordl_class_OVRAnchor+DeferredKey")]
cordl_type! {
    #[il2cpp("", "OVRAnchor/DeferredKey", feature = "OVRAnchor+DeferredKey")]
    struct OVRAnchor_DeferredKey {
        implements {
            crate::System::IEquatable_1<crate::GlobalNamespace::OVRAnchor_DeferredKey>,
        }
        fields {
            pub Space: u64,
            pub ComponentType: crate::GlobalNamespace::OVRPlugin_SpaceComponentType,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_OVRAnchor_DeferredKey0(other: crate::GlobalNamespace::OVRAnchor_DeferredKey) -> bool = "Equals";
            static fn FromEvent(eventData: crate::GlobalNamespace::OVRDeserialize_SpaceSetComponentStatusCompleteData) -> crate::GlobalNamespace::OVRAnchor_DeferredKey;
            virtual(2) fn GetHashCode() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_OVRAnchor+DeferredValue")]
cordl_type! {
    #[il2cpp("", "OVRAnchor/DeferredValue", feature = "OVRAnchor+DeferredValue")]
    struct OVRAnchor_DeferredValue {
        fields {
            pub Task: crate::GlobalNamespace::OVRTask_1<bool>,
            pub EnabledDesired: bool,
            pub RequestId: u64,
            pub Timeout: f64,
            pub StartTime: f32,
        }
    }
}
#[cfg(feature = "cordl_class_OVRAnchor+EraseResult")]
cordl_type! {
    #[il2cpp("", "OVRAnchor/EraseResult")]
    enum OVRAnchor_EraseResult: i32 {
        Success = 0i32,
        FailureRateLimited = -9004i32,
        FailurePermissionInsufficient = -9003i32,
        FailureInsufficientResources = -9000i32,
        FailurePersistenceNotEnabled = -2006i32,
        FailureInvalidAnchor = -1013i32,
        FailureDataIsInvalid = -1008i32,
        FailureUnsupported = -1004i32,
        Failure = -1000i32,
    }
}
#[cfg(feature = "cordl_class_OVRAnchor+FetchOptions")]
cordl_type! {
    #[il2cpp("", "OVRAnchor/FetchOptions", feature = "OVRAnchor+FetchOptions")]
    struct OVRAnchor_FetchOptions {
        fields {
            pub SingleUuid: crate::System::Nullable_1<crate::System::Guid>,
            pub Uuids: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Guid>>,
            pub SingleComponentType: __il::Gc<crate::System::Type>,
            pub ComponentTypes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>,
        }
        methods {
            inst fn DiscoverSpaces(requestId: __il::ByRefMut<u64>) -> crate::GlobalNamespace::OVRPlugin_Result;
            static fn GetSpaceComponentType(_cordl_type: __il::Gc<crate::System::Type>) -> crate::GlobalNamespace::OVRPlugin_SpaceComponentType;
        }
    }
}
#[cfg(feature = "cordl_class_OVRAnchor+FetchResult")]
cordl_type! {
    #[il2cpp("", "OVRAnchor/FetchResult")]
    enum OVRAnchor_FetchResult: i32 {
        Success = 0i32,
        FailureTooBright = -9006i32,
        FailureTooDark = -9005i32,
        FailureRateLimited = -9004i32,
        FailurePermissionInsufficient = -9003i32,
        FailureInsufficientView = -9002i32,
        FailureInsufficientResources = -9000i32,
        FailureDataIsInvalid = -1008i32,
        FailureUnsupported = -1004i32,
        FailureInvalidOption = -1001i32,
        Failure = -1000i32,
    }
}
#[cfg(feature = "cordl_class_OVRAnchor+FetchTaskData")]
cordl_type! {
    #[il2cpp("", "OVRAnchor/FetchTaskData", feature = "OVRAnchor+FetchTaskData")]
    struct OVRAnchor_FetchTaskData {
        fields {
            pub Anchors: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>,
            pub IncrementalResultsCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>, i32>>,
        }
    }
}
#[cfg(feature = "cordl_class_OVRAnchor+FilterUnion")]
cordl_type! {
    #[il2cpp("", "OVRAnchor/FilterUnion", feature = "OVRAnchor+FilterUnion")]
    struct OVRAnchor_FilterUnion, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<16, u64>,
        }
        accessors {
            unsafe fn Type, set_Type: crate::GlobalNamespace::OVRPlugin_SpaceDiscoveryFilterType = 0x0;
            unsafe fn ComponentFilter, set_ComponentFilter: crate::GlobalNamespace::OVRPlugin_SpaceDiscoveryFilterInfoComponents = 0x0;
            unsafe fn IdFilter, set_IdFilter: crate::GlobalNamespace::OVRPlugin_SpaceDiscoveryFilterInfoIds = 0x0;
        }
    }
}
#[cfg(feature = "cordl_class_OVRAnchor+SaveResult")]
cordl_type! {
    #[il2cpp("", "OVRAnchor/SaveResult")]
    enum OVRAnchor_SaveResult: i32 {
        Success = 0i32,
        FailureTooBright = -9006i32,
        FailureTooDark = -9005i32,
        FailureRateLimited = -9004i32,
        FailurePermissionInsufficient = -9003i32,
        FailureInsufficientView = -9002i32,
        FailureStorageAtCapacity = -9001i32,
        FailureInsufficientResources = -9000i32,
        FailurePersistenceNotEnabled = -2006i32,
        FailureInvalidAnchor = -1013i32,
        FailureDataIsInvalid = -1008i32,
        FailureUnsupported = -1004i32,
        Failure = -1000i32,
    }
}
#[cfg(feature = "cordl_class_OVRAnchor+ShareResult")]
cordl_type! {
    #[il2cpp("", "OVRAnchor/ShareResult")]
    enum OVRAnchor_ShareResult: i32 {
        Success = 0i32,
        FailurePermissionInsufficient = -9003i32,
        FailureSharableComponentNotEnabled = -2006i32,
        FailureNetworkRequestFailed = -2004i32,
        FailureNetworkTimeout = -2003i32,
        FailureLocalizationFailed = -2002i32,
        FailureMappingInsufficient = -2001i32,
        FailureCloudStorageDisabled = -2000i32,
        FailureHandleInvalid = -1013i32,
        FailureDataIsInvalid = -1008i32,
        FailureOperationFailed = -1006i32,
        FailureUnsupported = -1004i32,
        FailureInvalidParameter = -1001i32,
        Failure = -1000i32,
    }
}
#[cfg(feature = "cordl_class_OVRAnchor+Telemetry")]
cordl_type! {
    #[il2cpp("", "OVRAnchor/Telemetry", feature = "OVRAnchor+Telemetry")]
    class OVRAnchor_Telemetry: __il::Il2CppObject {
        types {
            #[cfg(feature = "OVRAnchor+Telemetry+Annotation")]
            pub Annotation = crate::GlobalNamespace::OVRAnchor_Telemetry_Annotation;
            #[cfg(feature = "OVRAnchor+Telemetry+Key")]
            pub Key = crate::GlobalNamespace::OVRAnchor_Telemetry_Key;
            #[cfg(feature = "OVRAnchor+Telemetry+MarkerId")]
            pub MarkerId = crate::GlobalNamespace::OVRAnchor_Telemetry_MarkerId;
        }
        methods {
            static fn AddMarker(requestId: u64, marker: crate::GlobalNamespace::OVRTelemetryMarker);
            static fn GetMarker(markerId: crate::GlobalNamespace::OVRAnchor_Telemetry_MarkerId, requestId: u64) -> crate::System::Nullable_1<crate::GlobalNamespace::OVRTelemetryMarker>;
            static fn GetRemove(markerId: crate::GlobalNamespace::OVRAnchor_Telemetry_MarkerId, requestId: u64) -> crate::System::Nullable_1<crate::GlobalNamespace::OVRTelemetryMarker>;
            static fn OnInit();
            static fn Remove(markerId: crate::GlobalNamespace::OVRAnchor_Telemetry_MarkerId, requestId: u64, marker: __il::ByRefMut<crate::GlobalNamespace::OVRTelemetryMarker>) -> bool;
            static fn SetAsyncResult(markerId: crate::GlobalNamespace::OVRAnchor_Telemetry_MarkerId, requestId: u64, result: i64) -> crate::System::Nullable_1<crate::GlobalNamespace::OVRTelemetryMarker>;
            static fn SetAsyncResultAndSend(markerId: crate::GlobalNamespace::OVRAnchor_Telemetry_MarkerId, requestId: u64, result: i64);
            static fn SetSyncResult(marker: crate::GlobalNamespace::OVRTelemetryMarker, requestId: u64, result: crate::GlobalNamespace::OVRPlugin_Result);
            static fn Start(markerId: crate::GlobalNamespace::OVRAnchor_Telemetry_MarkerId, requestId: u64, result: crate::GlobalNamespace::OVRPlugin_Result) -> crate::GlobalNamespace::OVRTelemetryMarker;
            static fn TryGetMarker(markerId: crate::GlobalNamespace::OVRAnchor_Telemetry_MarkerId, requestId: u64, marker: __il::ByRefMut<crate::GlobalNamespace::OVRTelemetryMarker>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRAnchor+Telemetry+Annotation")]
cordl_type! {
    #[il2cpp("", "OVRAnchor/Telemetry/Annotation", feature = "OVRAnchor+Telemetry+Annotation")]
    class OVRAnchor_Telemetry_Annotation: __il::Il2CppObject {
        consts {
            AsynchronousResult: &'static str = "async_result";
            ComponentTypes: &'static str = "component_types";
            DynamicObjectClasses: &'static str = "dynamic_object_classes";
            GroupCount: &'static str = "group_count";
            MaxResults: &'static str = "max_results";
            ResultsCount: &'static str = "results_count";
            SpaceCount: &'static str = "space_count";
            StorageLocation: &'static str = "storage_location";
            SynchronousResult: &'static str = "sync_result";
            Timeout: &'static str = "timeout";
            TotalFilterCount: &'static str = "total_filter_count";
            UuidCount: &'static str = "uuid_count";
        }
    }
}
#[cfg(feature = "cordl_class_OVRAnchor+Telemetry+Key")]
cordl_type! {
    #[il2cpp("", "OVRAnchor/Telemetry/Key", feature = "OVRAnchor+Telemetry+Key")]
    struct OVRAnchor_Telemetry_Key {
        implements {
            crate::System::IEquatable_1<crate::GlobalNamespace::OVRAnchor_Telemetry_Key>,
        }
        fields {
            pub _markerId: i32,
            pub _requestId: u64,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_OVRAnchor_Telemetry_Key0(other: crate::GlobalNamespace::OVRAnchor_Telemetry_Key) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor_OVRAnchor_Telemetry_MarkerId0(markerId: crate::GlobalNamespace::OVRAnchor_Telemetry_MarkerId, requestId: u64) = ".ctor";
            inst fn _ctor_OVRTelemetryMarker1(marker: crate::GlobalNamespace::OVRTelemetryMarker, requestId: u64) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRAnchor+Telemetry+MarkerId")]
cordl_type! {
    #[il2cpp("", "OVRAnchor/Telemetry/MarkerId")]
    enum OVRAnchor_Telemetry_MarkerId: i32 {
        DiscoverSpaces = 163054959i32,
        SaveSpaces = 163056974i32,
        EraseSpaces = 163061838i32,
        EraseSingleSpace = 163062284i32,
        SaveSpaceList = 163065048i32,
        ConfigureTracker = 163068237i32,
        QuerySpaces = 163069062i32,
    }
}
#[cfg(feature = "cordl_class_OVRAnchor+TrackableType")]
cordl_type! {
    #[il2cpp("", "OVRAnchor/TrackableType")]
    enum OVRAnchor_TrackableType: i32 {
        None = 0i32,
        Keyboard = 1i32,
    }
}
#[cfg(feature = "cordl_class_OVRAnchor+Tracker")]
cordl_type! {
    #[il2cpp("", "OVRAnchor/Tracker", feature = "OVRAnchor+Tracker")]
    class OVRAnchor_Tracker: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _configuration: crate::GlobalNamespace::OVRAnchor_TrackerConfiguration,
            pub _asyncOperationCount: i32,
            pub _dynamicObjectTracker: u64,
        }
        types {
            #[cfg(feature = "OVRAnchor+Tracker+AsyncLock")]
            pub AsyncLock = crate::GlobalNamespace::OVRAnchor_Tracker_AsyncLock;
            #[cfg(feature = "OVRAnchor+Tracker+__SetupDynamicObjectTracker_g__CreateAndConfigureTrackerAsync_5_1_d")]
            pub __SetupDynamicObjectTracker_g__CreateAndConfigureTrackerAsync_5_1_d = crate::GlobalNamespace::OVRAnchor_Tracker___SetupDynamicObjectTracker_g__CreateAndConfigureTrackerAsync_5_1_d;
        }
        methods {
            inst fn ConfigureAsync(configuration: crate::GlobalNamespace::OVRAnchor_TrackerConfiguration) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRAnchor_ConfigureTrackerResult>>;
            inst fn Dispose();
            inst fn FetchTrackablesAsync(anchors: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>, incrementalResultsCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>, i32>>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_2<__il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>, crate::GlobalNamespace::OVRAnchor_FetchResult>>;
            virtual(1) fn Finalize();
            ctor fn New();
            inst fn SetupDynamicObjectTracker(config: crate::GlobalNamespace::OVRAnchor_TrackerConfiguration) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRPlugin_Result>;
            static fn _SetupDynamicObjectTracker_g__CreateAndConfigureTrackerAsync_5_1(tracker: u64, config: crate::GlobalNamespace::OVRAnchor_TrackerConfiguration) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_2<u64, crate::GlobalNamespace::OVRPlugin_Result>> = "<SetupDynamicObjectTracker>g__CreateAndConfigureTrackerAsync|5_1";
            static fn _SetupDynamicObjectTracker_g__SetClassesAsync_5_0(tracker: u64, config: crate::GlobalNamespace::OVRAnchor_TrackerConfiguration) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRPlugin_Result>> = "<SetupDynamicObjectTracker>g__SetClassesAsync|5_0";
            inst fn _ctor() = ".ctor";
            inst fn get_Configuration() -> crate::GlobalNamespace::OVRAnchor_TrackerConfiguration;
        }
    }
}
#[cfg(feature = "cordl_class_OVRAnchor+TrackerConfiguration")]
cordl_type! {
    #[il2cpp("", "OVRAnchor/TrackerConfiguration", feature = "OVRAnchor+TrackerConfiguration")]
    struct OVRAnchor_TrackerConfiguration {
        implements {
            crate::System::IEquatable_1<crate::GlobalNamespace::OVRAnchor_TrackerConfiguration>,
        }
        fields {
            pub _KeyboardTrackingEnabled_k__BackingField: bool,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_OVRAnchor_TrackerConfiguration0(other: crate::GlobalNamespace::OVRAnchor_TrackerConfiguration) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetTrackableTypes(trackableTypes: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor_TrackableType>>);
            inst fn ResetDynamicObjects();
            inst fn SetDynamicObjectState(other: __il::ByRef<crate::GlobalNamespace::OVRAnchor_TrackerConfiguration>);
            inst fn ToDynamicObjectClasses(allocator: crate::Unity::Collections::Allocator) -> crate::GlobalNamespace::OVRNativeList_1<crate::GlobalNamespace::OVRPlugin_DynamicObjectClass>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_KeyboardTrackingEnabled() -> bool;
            static fn get_KeyboardTrackingSupported() -> bool;
            inst fn get_RequiresDynamicObjectTracker() -> bool;
            static fn op_Equality(lhs: crate::GlobalNamespace::OVRAnchor_TrackerConfiguration, rhs: crate::GlobalNamespace::OVRAnchor_TrackerConfiguration) -> bool;
            static fn op_Inequality(lhs: crate::GlobalNamespace::OVRAnchor_TrackerConfiguration, rhs: crate::GlobalNamespace::OVRAnchor_TrackerConfiguration) -> bool;
            inst fn set_KeyboardTrackingEnabled(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_OVRAnchor+Tracker+AsyncLock")]
cordl_type! {
    #[il2cpp("", "OVRAnchor/Tracker/AsyncLock", feature = "OVRAnchor+Tracker+AsyncLock")]
    struct OVRAnchor_Tracker_AsyncLock {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _tracker: __il::Gc<crate::GlobalNamespace::OVRAnchor_Tracker>,
        }
        methods {
            static fn AcquireAsync(tracker: __il::Gc<crate::GlobalNamespace::OVRAnchor_Tracker>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRAnchor_Tracker_AsyncLock>;
            inst fn Dispose();
            inst fn _ctor(tracker: __il::Gc<crate::GlobalNamespace::OVRAnchor_Tracker>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_OVRAnchor+Tracker+__SetupDynamicObjectTracker_g__CreateAndConfigureTrackerAsync_5_1_d"
)]
cordl_type! {
    #[il2cpp("", "OVRAnchor/Tracker/<<SetupDynamicObjectTracker>g__CreateAndConfigureTrackerAsync|5_1>d", feature = "OVRAnchor+Tracker+__SetupDynamicObjectTracker_g__CreateAndConfigureTrackerAsync_5_1_d")]
    struct OVRAnchor_Tracker___SetupDynamicObjectTracker_g__CreateAndConfigureTrackerAsync_5_1_d {
        implements {
            crate::System::Runtime::CompilerServices::IAsyncStateMachine,
        }
        fields {
            pub __1__state: i32,
            pub __t__builder: crate::GlobalNamespace::OVRTaskBuilder_1<crate::GlobalNamespace::OVRResult_2<u64, crate::GlobalNamespace::OVRPlugin_Result>>,
            pub tracker: u64,
            pub config: crate::GlobalNamespace::OVRAnchor_TrackerConfiguration,
            pub __7__wrap1: u64,
            pub __u__1: crate::GlobalNamespace::OVRTask_1_Awaiter<crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRPlugin_Result>>,
            pub __u__2: crate::GlobalNamespace::OVRTask_1_Awaiter<crate::GlobalNamespace::OVRResult_2<u64, crate::GlobalNamespace::OVRPlugin_Result>>,
        }
        methods {
            inst fn MoveNext();
            inst fn SetStateMachine(stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>);
        }
    }
}
#[cfg(feature = "cordl_class_OVRAnchor+__FetchTrackablesAsync_g__QuerySingleComponentAsync_18_0_d")]
cordl_type! {
    #[il2cpp("", "OVRAnchor/<<FetchTrackablesAsync>g__QuerySingleComponentAsync|18_0>d", feature = "OVRAnchor+__FetchTrackablesAsync_g__QuerySingleComponentAsync_18_0_d")]
    struct OVRAnchor___FetchTrackablesAsync_g__QuerySingleComponentAsync_18_0_d {
        implements {
            crate::System::Runtime::CompilerServices::IAsyncStateMachine,
        }
        fields {
            pub __1__state: i32,
            pub __t__builder: crate::GlobalNamespace::OVRTaskBuilder_1<crate::GlobalNamespace::OVRPlugin_Result>,
            pub componentType: crate::GlobalNamespace::OVRPlugin_SpaceComponentType,
            pub anchors: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>,
            pub trackableTypes: __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::GlobalNamespace::OVRAnchor_TrackableType>>,
            pub incrementalResultsCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>, i32>>,
            pub _anchorsWithComponent_5__2: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>,
            pub __7__wrap2: crate::GlobalNamespace::OVRObjectPool_ListScope_1<crate::GlobalNamespace::OVRAnchor>,
            pub __u__1: crate::GlobalNamespace::OVRTask_1_Awaiter<crate::GlobalNamespace::OVRPlugin_Result>,
        }
        methods {
            inst fn MoveNext();
            inst fn SetStateMachine(stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>);
        }
    }
}
