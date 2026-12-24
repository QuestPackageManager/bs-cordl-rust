use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSpatialAnchor")]
cordl_type! {
    #[il2cpp("", "OVRSpatialAnchor", feature = "OVRSpatialAnchor")]
    class OVRSpatialAnchor: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _startCalled: bool,
            pub _requestId: u64,
            pub _creationFailed: bool,
            pub _onLocalize: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>,
            pub __anchor_k__BackingField: crate::GlobalNamespace::OVRAnchor,
            pub _defaultSaveOptions: crate::GlobalNamespace::OVRSpatialAnchor_SaveOptions,
            pub _defaultEraseOptions: crate::GlobalNamespace::OVRSpatialAnchor_EraseOptions,
        }
        types {
            #[cfg(feature = "OVRSpatialAnchor+Development")]
            pub Development = crate::GlobalNamespace::OVRSpatialAnchor_Development;
            #[cfg(feature = "OVRSpatialAnchor+EraseOptions")]
            pub EraseOptions = crate::GlobalNamespace::OVRSpatialAnchor_EraseOptions;
            #[cfg(feature = "OVRSpatialAnchor+InvertedCapture_2")]
            pub InvertedCapture_2<TResult, TCapture> = crate::GlobalNamespace::OVRSpatialAnchor_InvertedCapture_2<TResult, TCapture>;
            #[cfg(feature = "OVRSpatialAnchor+LoadOptions")]
            pub LoadOptions = crate::GlobalNamespace::OVRSpatialAnchor_LoadOptions;
            #[cfg(feature = "OVRSpatialAnchor+MultiAnchorActionType")]
            pub MultiAnchorActionType = crate::GlobalNamespace::OVRSpatialAnchor_MultiAnchorActionType;
            #[cfg(feature = "OVRSpatialAnchor+MultiAnchorDelegatePair")]
            pub MultiAnchorDelegatePair = crate::GlobalNamespace::OVRSpatialAnchor_MultiAnchorDelegatePair;
            #[cfg(feature = "OVRSpatialAnchor+OperationResult")]
            pub OperationResult = crate::GlobalNamespace::OVRSpatialAnchor_OperationResult;
            #[cfg(feature = "OVRSpatialAnchor+SaveOptions")]
            pub SaveOptions = crate::GlobalNamespace::OVRSpatialAnchor_SaveOptions;
            #[cfg(feature = "OVRSpatialAnchor+UnboundAnchor")]
            pub UnboundAnchor = crate::GlobalNamespace::OVRSpatialAnchor_UnboundAnchor;
        }
        methods {
            static fn AreSortedUserListsEqual(sortedList1: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::GlobalNamespace::OVRSpaceUser>>, sortedList2: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::GlobalNamespace::OVRSpaceUser>>) -> bool;
            static fn CopyAnchorListIntoListFromPool(anchorList: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>;
            inst fn CreateSpatialAnchor();
            inst fn EraseAnchorAsync() -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRAnchor_EraseResult>>;
            static fn EraseAnchorsAsync(anchors: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>, uuids: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Guid>>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRAnchor_EraseResult>>;
            inst fn EraseAsync_0() -> crate::GlobalNamespace::OVRTask_1<bool> = "EraseAsync";
            inst fn EraseAsync_OVRSpatialAnchor_EraseOptions1(eraseOptions: crate::GlobalNamespace::OVRSpatialAnchor_EraseOptions) -> crate::GlobalNamespace::OVRTask_1<bool> = "EraseAsync";
            inst fn Erase_Action_2_0(onComplete: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>, bool>>) = "Erase";
            inst fn Erase_OVRSpatialAnchor_EraseOptions_Action_2_1(eraseOptions: crate::GlobalNamespace::OVRSpatialAnchor_EraseOptions, onComplete: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>, bool>>) = "Erase";
            static fn FromOVRAnchor(anchor: crate::GlobalNamespace::OVRAnchor, unboundAnchor: __il::ByRefMut<crate::GlobalNamespace::OVRSpatialAnchor_UnboundAnchor>) -> bool;
            inst fn GetListToStoreTheShareRequest(users: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRSpaceUser>>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>;
            inst fn GetTrackingSpacePose() -> crate::GlobalNamespace::OVRPose;
            inst fn InitializeFromExisting(space: crate::GlobalNamespace::OVRSpace, uuid: crate::System::Guid);
            static fn InitializeOnLoad();
            inst fn InitializeUnchecked(space: crate::GlobalNamespace::OVRSpace, uuid: crate::System::Guid);
            static fn InvokeMultiAnchorDelegate(requestId: u64, result: crate::GlobalNamespace::OVRSpatialAnchor_OperationResult, actionType: crate::GlobalNamespace::OVRSpatialAnchor_MultiAnchorActionType);
            inst fn LateUpdate();
            static fn LoadUnboundAnchors(options: crate::GlobalNamespace::OVRSpatialAnchor_LoadOptions, onComplete: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRSpatialAnchor_UnboundAnchor>>>>) -> bool;
            static fn LoadUnboundAnchorsAsync_IEnumerable_1_List_1_Action_2_0(uuids: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Guid>>, unboundAnchors: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRSpatialAnchor_UnboundAnchor>>, onIncrementalResultsAvailable: __il::Gc<crate::System::Action_2<__il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRSpatialAnchor_UnboundAnchor>>, i32>>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_2<__il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRSpatialAnchor_UnboundAnchor>>, crate::GlobalNamespace::OVRAnchor_FetchResult>> = "LoadUnboundAnchorsAsync";
            static fn LoadUnboundAnchorsAsync_OVRAnchor_FetchOptions_List_1_Action_2_1(fetchOptions: crate::GlobalNamespace::OVRAnchor_FetchOptions, unboundAnchors: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRSpatialAnchor_UnboundAnchor>>, resultsHandler: __il::Gc<crate::System::Action_2<__il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRSpatialAnchor_UnboundAnchor>>, i32>>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_2<__il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRSpatialAnchor_UnboundAnchor>>, crate::GlobalNamespace::OVRAnchor_FetchResult>> = "LoadUnboundAnchorsAsync";
            static fn LoadUnboundAnchorsAsync_OVRSpatialAnchor_LoadOptions2(options: crate::GlobalNamespace::OVRSpatialAnchor_LoadOptions) -> crate::GlobalNamespace::OVRTask_1<__il::Gc<__il::Il2CppArray<crate::GlobalNamespace::OVRSpatialAnchor_UnboundAnchor>>> = "LoadUnboundAnchorsAsync";
            static fn LoadUnboundSharedAnchorsAsync_Guid_IEnumerable_1_List_1_2(groupUuid: crate::System::Guid, allowedAnchorUuids: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Guid>>, unboundAnchors: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRSpatialAnchor_UnboundAnchor>>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_2<__il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRSpatialAnchor_UnboundAnchor>>, crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>> = "LoadUnboundSharedAnchorsAsync";
            static fn LoadUnboundSharedAnchorsAsync_Guid_List_1_1(groupUuid: crate::System::Guid, unboundAnchors: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRSpatialAnchor_UnboundAnchor>>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_2<__il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRSpatialAnchor_UnboundAnchor>>, crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>> = "LoadUnboundSharedAnchorsAsync";
            static fn LoadUnboundSharedAnchorsAsync_IEnumerable_1_List_1_0(uuids: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Guid>>, unboundAnchors: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRSpatialAnchor_UnboundAnchor>>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_2<__il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRSpatialAnchor_UnboundAnchor>>, crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>> = "LoadUnboundSharedAnchorsAsync";
            ctor fn New();
            inst fn OnDestroy();
            static fn OnShareSpacesComplete(requestId: u64, result: crate::GlobalNamespace::OVRSpatialAnchor_OperationResult);
            static fn OnSpaceEraseComplete(requestId: u64, result: bool, uuid: crate::System::Guid, location: crate::GlobalNamespace::OVRPlugin_SpaceStorageLocation);
            static fn OnSpaceListSaveComplete(requestId: u64, result: crate::GlobalNamespace::OVRSpatialAnchor_OperationResult);
            static fn OnSpaceQueryComplete(requestId: u64, queryResult: bool);
            static fn OnSpaceSaveComplete(requestId: u64, space: crate::GlobalNamespace::OVRSpace, result: bool, uuid: crate::System::Guid);
            static fn OnSpaceSetComponentStatusComplete(requestId: u64, result: bool, space: crate::GlobalNamespace::OVRSpace, uuid: crate::System::Guid, componentType: crate::GlobalNamespace::OVRPlugin_SpaceComponentType, enabled: bool);
            static fn OnSpatialAnchorCreateComplete(requestId: u64, success: bool, space: crate::GlobalNamespace::OVRSpace, uuid: crate::System::Guid);
            inst fn SaveAnchorAsync() -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRAnchor_SaveResult>>;
            static fn SaveAnchorsAsync(anchors: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRAnchor_SaveResult>>;
            inst fn SaveAsync_0() -> crate::GlobalNamespace::OVRTask_1<bool> = "SaveAsync";
            static fn SaveAsync_IEnumerable_1_OVRSpatialAnchor_SaveOptions2(anchors: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>, saveOptions: crate::GlobalNamespace::OVRSpatialAnchor_SaveOptions) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRSpatialAnchor_OperationResult> = "SaveAsync";
            inst fn SaveAsync_OVRSpatialAnchor_SaveOptions1(saveOptions: crate::GlobalNamespace::OVRSpatialAnchor_SaveOptions) -> crate::GlobalNamespace::OVRTask_1<bool> = "SaveAsync";
            static fn SaveBatchAnchors();
            inst fn Save_Action_2_0(onComplete: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>, bool>>) = "Save";
            static fn Save_ICollection_1_OVRSpatialAnchor_SaveOptions_Action_2_2(anchors: __il::Gc<crate::System::Collections::Generic::ICollection_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>, saveOptions: crate::GlobalNamespace::OVRSpatialAnchor_SaveOptions, onComplete: __il::Gc<crate::System::Action_2<__il::Gc<crate::System::Collections::Generic::ICollection_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>, crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>) = "Save";
            inst fn Save_OVRSpatialAnchor_SaveOptions_Action_2_1(saveOptions: crate::GlobalNamespace::OVRSpatialAnchor_SaveOptions, onComplete: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>, bool>>) = "Save";
            inst fn ShareAsyncInternal(users: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRSpaceUser>>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>;
            inst fn ShareAsync_Guid5(groupUuid: crate::System::Guid) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRAnchor_ShareResult>> = "ShareAsync";
            inst fn ShareAsync_IEnumerable_1_4(users: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::GlobalNamespace::OVRSpaceUser>>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRSpatialAnchor_OperationResult> = "ShareAsync";
            static fn ShareAsync_IEnumerable_1_Guid7(anchors: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>, groupUuid: crate::System::Guid) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRAnchor_ShareResult>> = "ShareAsync";
            static fn ShareAsync_IEnumerable_1_IEnumerable_1_6(anchors: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>, users: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::GlobalNamespace::OVRSpaceUser>>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRSpatialAnchor_OperationResult> = "ShareAsync";
            static fn ShareAsync_IEnumerable_1_IEnumerable_1_8(anchors: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>, groupUuids: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Guid>>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRAnchor_ShareResult>> = "ShareAsync";
            inst fn ShareAsync_OVRSpaceUser0(user: crate::GlobalNamespace::OVRSpaceUser) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRSpatialAnchor_OperationResult> = "ShareAsync";
            inst fn ShareAsync_OVRSpaceUser_OVRSpaceUser1(user1: crate::GlobalNamespace::OVRSpaceUser, user2: crate::GlobalNamespace::OVRSpaceUser) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRSpatialAnchor_OperationResult> = "ShareAsync";
            inst fn ShareAsync_OVRSpaceUser_OVRSpaceUser_OVRSpaceUser2(user1: crate::GlobalNamespace::OVRSpaceUser, user2: crate::GlobalNamespace::OVRSpaceUser, user3: crate::GlobalNamespace::OVRSpaceUser) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRSpatialAnchor_OperationResult> = "ShareAsync";
            inst fn ShareAsync_OVRSpaceUser_OVRSpaceUser_OVRSpaceUser_OVRSpaceUser3(user1: crate::GlobalNamespace::OVRSpaceUser, user2: crate::GlobalNamespace::OVRSpaceUser, user3: crate::GlobalNamespace::OVRSpaceUser, user4: crate::GlobalNamespace::OVRSpaceUser) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRSpatialAnchor_OperationResult> = "ShareAsync";
            static fn ShareBatchAnchors();
            static fn Share_ICollection_1_ICollection_1_Action_2_5(anchors: __il::Gc<crate::System::Collections::Generic::ICollection_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>, users: __il::Gc<crate::System::Collections::Generic::ICollection_1<crate::GlobalNamespace::OVRSpaceUser>>, onComplete: __il::Gc<crate::System::Action_2<__il::Gc<crate::System::Collections::Generic::ICollection_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>, crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>) = "Share";
            inst fn Share_IEnumerable_1_Action_1_4(users: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::GlobalNamespace::OVRSpaceUser>>, onComplete: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>) = "Share";
            inst fn Share_OVRSpaceUser_Action_1_0(user: crate::GlobalNamespace::OVRSpaceUser, onComplete: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>) = "Share";
            inst fn Share_OVRSpaceUser_OVRSpaceUser_Action_1_1(user1: crate::GlobalNamespace::OVRSpaceUser, user2: crate::GlobalNamespace::OVRSpaceUser, onComplete: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>) = "Share";
            inst fn Share_OVRSpaceUser_OVRSpaceUser_OVRSpaceUser_Action_1_2(user1: crate::GlobalNamespace::OVRSpaceUser, user2: crate::GlobalNamespace::OVRSpaceUser, user3: crate::GlobalNamespace::OVRSpaceUser, onComplete: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>) = "Share";
            inst fn Share_OVRSpaceUser_OVRSpaceUser_OVRSpaceUser_OVRSpaceUser_Action_1_3(user1: crate::GlobalNamespace::OVRSpaceUser, user2: crate::GlobalNamespace::OVRSpaceUser, user3: crate::GlobalNamespace::OVRSpaceUser, user4: crate::GlobalNamespace::OVRSpaceUser, onComplete: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>) = "Share";
            inst fn Start();
            static fn ThrowIfBound(uuid: crate::System::Guid);
            static fn ToNativeArray(anchors: __il::Gc<crate::System::Collections::Generic::ICollection_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>) -> crate::Unity::Collections::NativeArray_1<u64>;
            static fn TryGetPose(space: crate::GlobalNamespace::OVRSpace, pose: __il::ByRefMut<crate::GlobalNamespace::OVRPose>) -> bool;
            static fn TryGetUnbound(anchor: crate::GlobalNamespace::OVRAnchor, unboundAnchor: __il::ByRefMut<crate::GlobalNamespace::OVRSpatialAnchor_UnboundAnchor>) -> bool;
            inst fn Update();
            inst fn UpdateTransform();
            inst fn WhenCreatedAsync() -> crate::GlobalNamespace::OVRTask_1<bool>;
            inst fn WhenLocalizedAsync() -> crate::GlobalNamespace::OVRTask_1<bool>;
            inst fn _ctor() = ".ctor";
            inst fn add_OnLocalize(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>);
            inst fn add__onLocalize(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>);
            inst fn get_Created() -> bool;
            inst fn get_Localized() -> bool;
            inst fn get_PendingCreation() -> bool;
            inst fn get_Space() -> crate::GlobalNamespace::OVRSpace;
            inst fn get_Uuid() -> crate::System::Guid;
            inst fn get__anchor() -> crate::GlobalNamespace::OVRAnchor;
            inst fn remove_OnLocalize(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>);
            inst fn remove__onLocalize(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>);
            inst fn set__anchor(value: crate::GlobalNamespace::OVRAnchor);
        }
    }
}
#[cfg(feature = "cordl_class_OVRSpatialAnchor+Development")]
cordl_type! {
    #[il2cpp("", "OVRSpatialAnchor/Development", feature = "OVRSpatialAnchor+Development")]
    class OVRSpatialAnchor_Development: __il::Il2CppObject {
        methods {
            static fn Log(message: __il::Gc<__il::Il2CppString>);
            static fn LogError(message: __il::Gc<__il::Il2CppString>);
            static fn LogRequest(requestId: u64, message: __il::Gc<__il::Il2CppString>);
            static fn LogRequestOrError(requestId: u64, result: crate::GlobalNamespace::OVRPlugin_Result, successMessage: __il::Gc<__il::Il2CppString>, failureMessage: __il::Gc<__il::Il2CppString>);
            static fn LogRequestResult(requestId: u64, result: bool, successMessage: __il::Gc<__il::Il2CppString>, failureMessage: __il::Gc<__il::Il2CppString>);
            static fn LogWarning(message: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_OVRSpatialAnchor+EraseOptions")]
cordl_type! {
    #[il2cpp("", "OVRSpatialAnchor/EraseOptions", feature = "OVRSpatialAnchor+EraseOptions")]
    struct OVRSpatialAnchor_EraseOptions {
        fields {
            pub Storage: crate::GlobalNamespace::OVRSpace_StorageLocation,
        }
    }
}
#[cfg(feature = "cordl_class_OVRSpatialAnchor+InvertedCapture_2")]
cordl_type! {
    #[il2cpp("", "OVRSpatialAnchor/InvertedCapture`2", feature = "OVRSpatialAnchor+InvertedCapture_2")]
    struct OVRSpatialAnchor_InvertedCapture_2<TResult, TCapture> {
        fields {
            pub _capture: TCapture,
            pub _callback: __il::Gc<crate::System::Action_2<TCapture, TResult>>,
        }
        methods {
            static fn ContinueTaskWith(task: crate::GlobalNamespace::OVRTask_1<TResult>, onCompleted: __il::Gc<crate::System::Action_2<TCapture, TResult>>, state: TCapture);
            static fn Invoke(result: TResult, invertedCapture: crate::GlobalNamespace::OVRSpatialAnchor_InvertedCapture_2<TResult, TCapture>);
            inst fn _ctor(callback: __il::Gc<crate::System::Action_2<TCapture, TResult>>, capture: TCapture) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRSpatialAnchor+LoadOptions")]
cordl_type! {
    #[il2cpp("", "OVRSpatialAnchor/LoadOptions", feature = "OVRSpatialAnchor+LoadOptions")]
    struct OVRSpatialAnchor_LoadOptions {
        fields {
            pub _StorageLocation_k__BackingField: crate::GlobalNamespace::OVRSpace_StorageLocation,
            pub _MaxAnchorCount_k__BackingField: i32,
            pub _Timeout_k__BackingField: f64,
            pub _uuids: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::System::Guid>>,
        }
        consts {
            MaxSupported: i32 = 1024i32;
        }
        methods {
            inst fn ToQueryOptions() -> crate::GlobalNamespace::OVRSpaceQuery_Options;
            inst fn get_MaxAnchorCount() -> i32;
            inst fn get_StorageLocation() -> crate::GlobalNamespace::OVRSpace_StorageLocation;
            inst fn get_Timeout() -> f64;
            inst fn get_Uuids() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::System::Guid>>;
            inst fn set_MaxAnchorCount(value: i32);
            inst fn set_StorageLocation(value: crate::GlobalNamespace::OVRSpace_StorageLocation);
            inst fn set_Timeout(value: f64);
            inst fn set_Uuids(value: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::System::Guid>>);
        }
    }
}
#[cfg(feature = "cordl_class_OVRSpatialAnchor+MultiAnchorActionType")]
cordl_type! {
    #[il2cpp("", "OVRSpatialAnchor/MultiAnchorActionType")]
    enum OVRSpatialAnchor_MultiAnchorActionType: i32 {
        Save = 0i32,
        Share = 1i32,
    }
}
#[cfg(feature = "cordl_class_OVRSpatialAnchor+MultiAnchorDelegatePair")]
cordl_type! {
    #[il2cpp("", "OVRSpatialAnchor/MultiAnchorDelegatePair", feature = "OVRSpatialAnchor+MultiAnchorDelegatePair")]
    struct OVRSpatialAnchor_MultiAnchorDelegatePair {
        fields {
            pub Anchors: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>,
            pub Delegate: __il::Gc<crate::System::Action_2<__il::Gc<crate::System::Collections::Generic::ICollection_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>, crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>,
        }
    }
}
#[cfg(feature = "cordl_class_OVRSpatialAnchor+OperationResult")]
cordl_type! {
    #[il2cpp("", "OVRSpatialAnchor/OperationResult")]
    enum OVRSpatialAnchor_OperationResult: i32 {
        Failure = -1000i32,
        Failure_DataIsInvalid = -1008i32,
        Failure_GroupNotFound = -2009i32,
        Failure_InvalidParameter = -1001i32,
        Failure_SpaceCloudStorageDisabled = -2000i32,
        Failure_SpaceLocalizationFailed = -2002i32,
        Failure_SpaceMappingInsufficient = -2001i32,
        Failure_SpaceNetworkRequestFailed = -2004i32,
        Failure_SpaceNetworkTimeout = -2003i32,
        Success = 0i32,
    }
}
#[cfg(feature = "cordl_class_OVRSpatialAnchor+SaveOptions")]
cordl_type! {
    #[il2cpp("", "OVRSpatialAnchor/SaveOptions", feature = "OVRSpatialAnchor+SaveOptions")]
    struct OVRSpatialAnchor_SaveOptions {
        fields {
            pub Storage: crate::GlobalNamespace::OVRSpace_StorageLocation,
        }
    }
}
#[cfg(feature = "cordl_class_OVRSpatialAnchor+UnboundAnchor")]
cordl_type! {
    #[il2cpp("", "OVRSpatialAnchor/UnboundAnchor", feature = "OVRSpatialAnchor+UnboundAnchor")]
    struct OVRSpatialAnchor_UnboundAnchor {
        fields {
            pub _space: crate::GlobalNamespace::OVRSpace,
            pub _Uuid_k__BackingField: crate::System::Guid,
        }
        methods {
            inst fn BindTo(spatialAnchor: __il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>);
            inst fn Localize(onComplete: __il::Gc<crate::System::Action_2<crate::GlobalNamespace::OVRSpatialAnchor_UnboundAnchor, bool>>, timeout: f64);
            inst fn LocalizeAsync(timeout: f64) -> crate::GlobalNamespace::OVRTask_1<bool>;
            inst fn TryGetPose(pose: __il::ByRefMut<crate::UnityEngine::Pose>) -> bool;
            inst fn _ctor(space: crate::GlobalNamespace::OVRSpace, uuid: crate::System::Guid) = ".ctor";
            inst fn get_Localized() -> bool;
            inst fn get_Localizing() -> bool;
            inst fn get_Pose() -> crate::UnityEngine::Pose;
            inst fn get_Uuid() -> crate::System::Guid;
        }
    }
}
