use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSceneManager")]
cordl_type! {
    #[il2cpp("", "OVRSceneManager", feature = "OVRSceneManager")]
    class OVRSceneManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub PlanePrefab: __il::Gc<crate::GlobalNamespace::OVRSceneAnchor>,
            pub VolumePrefab: __il::Gc<crate::GlobalNamespace::OVRSceneAnchor>,
            pub PrefabOverrides: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRScenePrefabOverride>>>,
            pub ActiveRoomsOnly: bool,
            pub VerboseLogging: bool,
            pub MaxSceneAnchorUpdatesPerFrame: i32,
            pub _initialAnchorParent: __il::Gc<crate::UnityEngine::Transform>,
            pub SceneModelLoadedSuccessfully: __il::Gc<crate::System::Action>,
            pub NoSceneModelToLoad: __il::Gc<crate::System::Action>,
            pub LoadSceneModelFailedPermissionNotGranted: __il::Gc<crate::System::Action>,
            pub SceneCaptureReturnedWithoutError: __il::Gc<crate::System::Action>,
            pub UnexpectedErrorWithSceneCapture: __il::Gc<crate::System::Action>,
            pub NewSceneModelAvailable: __il::Gc<crate::System::Action>,
            pub RoomLayout: __il::Gc<crate::GlobalNamespace::OVRSceneManager_RoomLayoutInformation>,
            pub _sceneCaptureRequestId: u64,
            pub _cameraRig: __il::Gc<crate::GlobalNamespace::OVRCameraRig>,
            pub _sceneAnchorUpdateIndex: i32,
            pub _hasLoadBeenRequested: bool,
        }
        consts {
            DeprecationMessage: &'static str = "OVRSceneManager and associated classes are deprecated (v65), please use MR Utility Kit instead (https://developer.oculus.com/documentation/unity/unity-mr-utility-kit-overview)";
        }
        types {
            #[cfg(feature = "OVRSceneManager+Classification")]
            pub Classification = crate::GlobalNamespace::OVRSceneManager_Classification;
            #[cfg(feature = "OVRSceneManager+Development")]
            pub Development = crate::GlobalNamespace::OVRSceneManager_Development;
            #[cfg(feature = "OVRSceneManager+LoadSceneModelResult")]
            pub LoadSceneModelResult = crate::GlobalNamespace::OVRSceneManager_LoadSceneModelResult;
            #[cfg(feature = "OVRSceneManager+LogForwarder")]
            pub LogForwarder = crate::GlobalNamespace::OVRSceneManager_LogForwarder;
            #[cfg(feature = "OVRSceneManager+Metrics")]
            pub Metrics = crate::GlobalNamespace::OVRSceneManager_Metrics;
            #[cfg(feature = "OVRSceneManager+RoomLayoutInformation")]
            pub RoomLayoutInformation = crate::GlobalNamespace::OVRSceneManager_RoomLayoutInformation;
            #[cfg(feature = "OVRSceneManager+RoomLayoutUuids")]
            pub RoomLayoutUuids = crate::GlobalNamespace::OVRSceneManager_RoomLayoutUuids;
            #[cfg(feature = "OVRSceneManager+__LoadSceneModel_g__AwaitTask_40_0_d")]
            pub __LoadSceneModel_g__AwaitTask_40_0_d = crate::GlobalNamespace::OVRSceneManager___LoadSceneModel_g__AwaitTask_40_0_d;
        }
        methods {
            inst fn Awake();
            static fn CheckClassificationsInRooms(success: bool, rooms: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>, requestedAnchorClassifications: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>, task: crate::GlobalNamespace::OVRTask_1<bool>);
            static fn CheckIfAnchorsContainClassifications(success: bool, roomAnchors: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>, requestedAnchorClassifications: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>, task: crate::GlobalNamespace::OVRTask_1<bool>);
            static fn CheckIfClassificationsAreValid(requestedAnchorClassifications: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>);
            static fn CollectLabelsFromAnchors(anchors: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>, labels: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>);
            inst fn DestroyExistingAnchors();
            inst fn DoesRoomSetupExist(requestedAnchorClassifications: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>) -> crate::GlobalNamespace::OVRTask_1<bool>;
            static fn FetchAnchorsAsync_IEnumerable_1_List_1_1(uuids: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Guid>>, anchors: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>) -> crate::GlobalNamespace::OVRTask_1<bool> = "FetchAnchorsAsync";
            static fn FetchAnchorsAsync_List_1_Action_2_0<T>(anchors: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>, incrementalResultsCallback: __il::Gc<crate::System::Action_2<__il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>, i32>>) -> crate::GlobalNamespace::OVRTask_1<bool> = "FetchAnchorsAsync";
            static fn FilterByActiveRoom(rooms: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>, layouts: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::OVRAnchor, crate::GlobalNamespace::OVRSceneManager_RoomLayoutUuids>>) -> crate::GlobalNamespace::OVRTask_1<crate::System::ValueTuple_2<crate::GlobalNamespace::OVRSceneManager_LoadSceneModelResult, i32>>;
            inst fn GetRoomLayoutInformation() -> __il::Gc<crate::GlobalNamespace::OVRSceneManager_RoomLayoutInformation>;
            static fn GetUuidsToQuery(anchor: crate::GlobalNamespace::OVRAnchor, uuidsToQuery: __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::System::Guid>>);
            inst fn InstantiateSceneAnchor(anchor: crate::GlobalNamespace::OVRAnchor, prefab: __il::Gc<crate::GlobalNamespace::OVRSceneAnchor>) -> __il::Gc<crate::GlobalNamespace::OVRSceneAnchor>;
            static fn IsUserInRoom(userPosition: crate::UnityEngine::Vector3, floor: crate::GlobalNamespace::OVRAnchor, ceiling: crate::GlobalNamespace::OVRAnchor) -> bool;
            inst fn LoadSceneModel() -> bool;
            inst fn LoadSceneModelAsync() -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRSceneManager_LoadSceneModelResult>;
            static fn Log(message: __il::Gc<__il::Il2CppString>, gameObject: __il::Gc<crate::UnityEngine::GameObject>);
            static fn LogError(message: __il::Gc<__il::Il2CppString>, gameObject: __il::Gc<crate::UnityEngine::GameObject>);
            static fn LogResult(value: crate::GlobalNamespace::OVRAnchor_FetchResult);
            static fn LogWarning(message: __il::Gc<__il::Il2CppString>, gameObject: __il::Gc<crate::UnityEngine::GameObject>);
            ctor fn New();
            inst fn OVRManager_SceneCaptureComplete(requestId: u64, result: bool);
            inst fn OnApplicationPause(isPaused: bool);
            inst fn OnDisable();
            inst fn OnEnable();
            static fn OnTrackingSpaceChanged(trackingSpace: __il::Gc<crate::UnityEngine::Transform>);
            static fn PointInPolygon2D(boundaryVertices: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector2>, target: crate::UnityEngine::Vector2) -> bool;
            inst fn ProcessBatch(rooms: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>, startingIndex: i32) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRSceneManager_Metrics>;
            inst fn QueryForExistingAnchorsTransform();
            inst fn RequestSceneCapture_0() -> bool = "RequestSceneCapture";
            inst fn RequestSceneCapture_IEnumerable_1_1(requestedAnchorClassifications: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>) -> bool = "RequestSceneCapture";
            inst fn RequestSceneCapture_Il2CppString2(requestString: __il::Gc<__il::Il2CppString>) -> bool = "RequestSceneCapture";
            inst fn Start();
            inst fn Update();
            static fn UpdateAllSceneAnchors();
            inst fn UpdateSomeSceneAnchors();
            inst fn _LoadSceneModel_g__AwaitTask_40_0(task: crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRSceneManager_LoadSceneModelResult>) = "<LoadSceneModel>g__AwaitTask|40_0";
            inst fn _LoadSceneModel_g__InterpretResult_40_1(result: crate::GlobalNamespace::OVRSceneManager_LoadSceneModelResult) -> bool = "<LoadSceneModel>g__InterpretResult|40_1";
            inst fn _ctor() = ".ctor";
            inst fn add_LoadSceneModelFailedPermissionNotGranted(value: __il::Gc<crate::System::Action>);
            inst fn get_InitialAnchorParent() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_Verbose() -> crate::System::Nullable_1<crate::GlobalNamespace::OVRSceneManager_LogForwarder>;
            inst fn remove_LoadSceneModelFailedPermissionNotGranted(value: __il::Gc<crate::System::Action>);
            inst fn set_InitialAnchorParent(value: __il::Gc<crate::UnityEngine::Transform>);
        }
    }
}
#[cfg(feature = "cordl_class_OVRSceneManager+Classification")]
cordl_type! {
    #[il2cpp("", "OVRSceneManager/Classification", feature = "OVRSceneManager+Classification")]
    class OVRSceneManager_Classification: __il::Il2CppObject {
        consts {
            Bed: &'static str = "BED";
            Ceiling: &'static str = "CEILING";
            Couch: &'static str = "COUCH";
            Desk: &'static str = "DESK";
            DoorFrame: &'static str = "DOOR_FRAME";
            Floor: &'static str = "FLOOR";
            GlobalMesh: &'static str = "GLOBAL_MESH";
            InvisibleWallFace: &'static str = "INVISIBLE_WALL_FACE";
            Lamp: &'static str = "LAMP";
            Other: &'static str = "OTHER";
            Plant: &'static str = "PLANT";
            Screen: &'static str = "SCREEN";
            Storage: &'static str = "STORAGE";
            Table: &'static str = "TABLE";
            WallArt: &'static str = "WALL_ART";
            WallFace: &'static str = "WALL_FACE";
            WindowFrame: &'static str = "WINDOW_FRAME";
        }
        methods {
            static fn get_List() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>;
            static fn get_Set() -> __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>;
        }
    }
}
#[cfg(feature = "cordl_class_OVRSceneManager+Development")]
cordl_type! {
    #[il2cpp("", "OVRSceneManager/Development", feature = "OVRSceneManager+Development")]
    class OVRSceneManager_Development: __il::Il2CppObject {
        methods {
            static fn Log(context: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>, gameObject: __il::Gc<crate::UnityEngine::GameObject>);
            static fn LogError(context: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>, gameObject: __il::Gc<crate::UnityEngine::GameObject>);
            static fn LogWarning(context: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>, gameObject: __il::Gc<crate::UnityEngine::GameObject>);
        }
    }
}
#[cfg(feature = "cordl_class_OVRSceneManager+LoadSceneModelResult")]
cordl_type! {
    #[il2cpp("", "OVRSceneManager/LoadSceneModelResult")]
    enum OVRSceneManager_LoadSceneModelResult: i32 {
        FailureScenePermissionNotGranted = -1i32,
        FailureUnexpectedError = -2i32,
        NoSceneModelToLoad = 1i32,
        Success = 0i32,
    }
}
#[cfg(feature = "cordl_class_OVRSceneManager+LogForwarder")]
cordl_type! {
    #[il2cpp("", "OVRSceneManager/LogForwarder", feature = "OVRSceneManager+LogForwarder")]
    struct OVRSceneManager_LogForwarder, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            inst fn Log(context: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>, gameObject: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn LogError(context: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>, gameObject: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn LogWarning(context: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>, gameObject: __il::Gc<crate::UnityEngine::GameObject>);
        }
    }
}
#[cfg(feature = "cordl_class_OVRSceneManager+Metrics")]
cordl_type! {
    #[il2cpp("", "OVRSceneManager/Metrics", feature = "OVRSceneManager+Metrics")]
    struct OVRSceneManager_Metrics {
        fields {
            pub TotalRoomCount: i32,
            pub CandidateRoomCount: i32,
            pub Loaded: i32,
            pub Failed: i32,
            pub SkippedUserNotInRoom: i32,
            pub SkippedAlreadyInstantiated: i32,
        }
        methods {
            static fn op_Addition(lhs: crate::GlobalNamespace::OVRSceneManager_Metrics, rhs: crate::GlobalNamespace::OVRSceneManager_Metrics) -> crate::GlobalNamespace::OVRSceneManager_Metrics;
        }
    }
}
#[cfg(feature = "cordl_class_OVRSceneManager+RoomLayoutInformation")]
cordl_type! {
    #[il2cpp("", "OVRSceneManager/RoomLayoutInformation", feature = "OVRSceneManager+RoomLayoutInformation")]
    class OVRSceneManager_RoomLayoutInformation: __il::Il2CppObject {
        fields {
            pub Floor: __il::Gc<crate::GlobalNamespace::OVRScenePlane>,
            pub Ceiling: __il::Gc<crate::GlobalNamespace::OVRScenePlane>,
            pub Walls: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRScenePlane>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRSceneManager+RoomLayoutUuids")]
cordl_type! {
    #[il2cpp("", "OVRSceneManager/RoomLayoutUuids", feature = "OVRSceneManager+RoomLayoutUuids")]
    struct OVRSceneManager_RoomLayoutUuids {
        fields {
            pub Floor: crate::System::Guid,
            pub Ceiling: crate::System::Guid,
            pub Walls: __il::Gc<__il::Il2CppArray<crate::System::Guid>>,
        }
    }
}
#[cfg(feature = "cordl_class_OVRSceneManager+__LoadSceneModel_g__AwaitTask_40_0_d")]
cordl_type! {
    #[il2cpp("", "OVRSceneManager/<<LoadSceneModel>g__AwaitTask|40_0>d", feature = "OVRSceneManager+__LoadSceneModel_g__AwaitTask_40_0_d")]
    struct OVRSceneManager___LoadSceneModel_g__AwaitTask_40_0_d {
        implements {
            crate::System::Runtime::CompilerServices::IAsyncStateMachine,
        }
        fields {
            pub __1__state: i32,
            pub __t__builder: crate::System::Runtime::CompilerServices::AsyncVoidMethodBuilder,
            pub task: crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRSceneManager_LoadSceneModelResult>,
            pub __4__this: __il::Gc<crate::GlobalNamespace::OVRSceneManager>,
            pub __u__1: crate::GlobalNamespace::OVRTask_1_Awaiter<crate::GlobalNamespace::OVRSceneManager_LoadSceneModelResult>,
        }
        methods {
            inst fn MoveNext();
            inst fn SetStateMachine(stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>);
        }
    }
}
