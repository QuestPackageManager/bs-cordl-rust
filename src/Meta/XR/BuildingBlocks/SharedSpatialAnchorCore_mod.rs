use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+BuildingBlocks+SharedSpatialAnchorCore")]
cordl_type! {
    #[il2cpp("Meta.XR.BuildingBlocks", "SharedSpatialAnchorCore", feature = "Meta+XR+BuildingBlocks+SharedSpatialAnchorCore")]
    class SharedSpatialAnchorCore: crate::Meta::XR::BuildingBlocks::SpatialAnchorCoreBuildingBlock, marker = UnityObject {
        fields {
            pub _onSpatialAnchorsShareCompleted: __il::Gc<crate::UnityEngine::Events::UnityEvent_2<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>, crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>,
            pub _onSpatialAnchorsShareToGroupCompleted: __il::Gc<crate::UnityEngine::Events::UnityEvent_2<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>, crate::GlobalNamespace::OVRAnchor_ShareResult>>,
            pub _onSharedSpatialAnchorsLoadCompleted: __il::Gc<crate::UnityEngine::Events::UnityEvent_2<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>, crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>,
            pub _onShareCompleted: __il::Gc<crate::System::Action_2<crate::GlobalNamespace::OVRSpatialAnchor_OperationResult, __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>>>,
            pub _onShareToGroupCompleted: __il::Gc<crate::System::Action_2<crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRAnchor_ShareResult>, __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>>>,
        }
        methods {
            inst fn InitSpatialAnchor(anchor: __il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn InstantiateSpatialAnchor(prefab: __il::Gc<crate::UnityEngine::GameObject>, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion);
            virtual(4) fn LoadAndInstantiateAnchors(prefab: __il::Gc<crate::UnityEngine::GameObject>, uuids: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::Guid>>);
            inst fn LoadAndInstantiateAnchorsFromGroup(prefab: __il::Gc<crate::UnityEngine::GameObject>, groupUuid: crate::System::Guid);
            inst fn LoadSharedSpatialAnchorsRoutine(prefab: __il::Gc<crate::UnityEngine::GameObject>, result: crate::GlobalNamespace::OVRResult_2<__il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRSpatialAnchor_UnboundAnchor>>, crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnShareCompleted(result: crate::GlobalNamespace::OVRSpatialAnchor_OperationResult, anchors: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>);
            inst fn OnShareToGroupCompleted(result: crate::GlobalNamespace::OVRResult_1<crate::GlobalNamespace::OVRAnchor_ShareResult>, anchors: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>);
            inst fn ShareSpatialAnchors_Guid1(anchors: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>, groupUuid: crate::System::Guid) = "ShareSpatialAnchors";
            inst fn ShareSpatialAnchors_List_1_0(anchors: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>, users: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRSpaceUser>>) = "ShareSpatialAnchors";
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_OnSharedSpatialAnchorsLoadCompleted() -> __il::Gc<crate::UnityEngine::Events::UnityEvent_2<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>, crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>;
            inst fn get_OnSpatialAnchorsShareCompleted() -> __il::Gc<crate::UnityEngine::Events::UnityEvent_2<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>, crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>;
            inst fn get_OnSpatialAnchorsShareToGroupCompleted() -> __il::Gc<crate::UnityEngine::Events::UnityEvent_2<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>, crate::GlobalNamespace::OVRAnchor_ShareResult>>;
            inst fn set_OnSharedSpatialAnchorsLoadCompleted(value: __il::Gc<crate::UnityEngine::Events::UnityEvent_2<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>, crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>);
            inst fn set_OnSpatialAnchorsShareCompleted(value: __il::Gc<crate::UnityEngine::Events::UnityEvent_2<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>, crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>);
            inst fn set_OnSpatialAnchorsShareToGroupCompleted(value: __il::Gc<crate::UnityEngine::Events::UnityEvent_2<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>, crate::GlobalNamespace::OVRAnchor_ShareResult>>);
        }
    }
}
