use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Colocation+SharedAnchorManager")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Colocation", "SharedAnchorManager", feature = "Meta+XR+MultiplayerBlocks+Colocation+SharedAnchorManager")]
    class SharedAnchorManager: __il::Il2CppObject {
        fields {
            pub _localAnchors: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>,
            pub _sharedAnchors: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>,
            pub _userShareList: __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::GlobalNamespace::OVRSpaceUser>>,
            pub _saveAnchorSaveToCloudIsSuccessful: bool,
            pub _shareAnchorIsSuccessful: bool,
            pub _retrieveAnchorIsSuccessful: bool,
            pub _localizationTasks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Threading::Tasks::Task>>>,
            pub _localizationTcsList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Threading::Tasks::TaskCompletionSource_1<bool>>>>,
            pub _AnchorPrefab_k__BackingField: __il::Gc<crate::UnityEngine::GameObject>,
            pub _ssaCore: __il::Gc<crate::Meta::XR::BuildingBlocks::SharedSpatialAnchorCore>,
        }
        consts {
            RetrieveAnchorWaitTimeThreshold: i32 = 10000i32;
            SaveAnchorWaitTimeThreshold: i32 = 10000i32;
            ShareAnchorWaitTimeThreshold: i32 = 10000i32;
        }
        methods {
            inst fn AnchorCreationTask(position: crate::UnityEngine::Vector3, orientation: crate::UnityEngine::Quaternion) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::System::ValueTuple_2<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>, crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>>;
            inst fn CheckIfRetrievingAnchorServiceHung();
            inst fn CheckIfSavingAnchorsServiceHung();
            inst fn CheckIfSharingAnchorServiceHung();
            inst fn CreateAlignmentAnchor() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>;
            inst fn CreateAnchor(position: crate::UnityEngine::Vector3, orientation: crate::UnityEngine::Quaternion) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::System::ValueTuple_2<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>, crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>>;
            ctor fn New(ssaCore: __il::Gc<crate::Meta::XR::BuildingBlocks::SharedSpatialAnchorCore>);
            inst fn RetrieveAnchors(anchorIds: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::Guid>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>>>;
            inst fn RetrieveAnchorsFromGroup(groupUuid: crate::System::Guid) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>>>;
            inst fn ShareAnchorsWithGroup(groupUuid: crate::System::Guid) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn ShareAnchorsWithUser(userId: u64) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn StopSharingAnchorsWithUser(userId: u64);
            inst fn _ctor(ssaCore: __il::Gc<crate::Meta::XR::BuildingBlocks::SharedSpatialAnchorCore>) = ".ctor";
            inst fn get_AnchorPrefab() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_LocalAnchors() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>;
            inst fn set_AnchorPrefab(value: __il::Gc<crate::UnityEngine::GameObject>);
        }
    }
}
