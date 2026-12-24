use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+BuildingBlocks+SpatialAnchorCoreBuildingBlock")]
cordl_type! {
    #[il2cpp("Meta.XR.BuildingBlocks", "SpatialAnchorCoreBuildingBlock", feature = "Meta+XR+BuildingBlocks+SpatialAnchorCoreBuildingBlock")]
    class SpatialAnchorCoreBuildingBlock: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _onAnchorCreateCompleted: __il::Gc<crate::UnityEngine::Events::UnityEvent_2<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>, crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>,
            pub _onAnchorsLoadCompleted: __il::Gc<crate::UnityEngine::Events::UnityEvent_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>>>,
            pub _onAnchorsEraseAllCompleted: __il::Gc<crate::UnityEngine::Events::UnityEvent_1<crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>,
            pub _onAnchorEraseCompleted: __il::Gc<crate::UnityEngine::Events::UnityEvent_2<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>, crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>,
            pub _Result_k__BackingField: crate::GlobalNamespace::OVRSpatialAnchor_OperationResult,
        }
        methods {
            inst fn EraseAllAnchors();
            inst fn EraseAnchorByUuid(uuid: crate::System::Guid);
            inst fn EraseAnchorByUuidAsync(anchor: __il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn EraseAnchorsAsync();
            static fn GetFirstInstance() -> __il::Gc<crate::Meta::XR::BuildingBlocks::SpatialAnchorCoreBuildingBlock>;
            inst fn InitSpatialAnchorAsync(anchor: __il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>);
            inst fn InstantiateSpatialAnchor(prefab: __il::Gc<crate::UnityEngine::GameObject>, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion);
            inst fn LoadAnchorsAsync(prefab: __il::Gc<crate::UnityEngine::GameObject>, uuids: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Guid>>);
            virtual(4) fn LoadAndInstantiateAnchors(prefab: __il::Gc<crate::UnityEngine::GameObject>, uuids: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::Guid>>);
            ctor fn New();
            inst fn SaveAsync(anchor: __il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn WaitForInit(anchor: __il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _ctor() = ".ctor";
            inst fn get_OnAnchorCreateCompleted() -> __il::Gc<crate::UnityEngine::Events::UnityEvent_2<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>, crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>;
            inst fn get_OnAnchorEraseCompleted() -> __il::Gc<crate::UnityEngine::Events::UnityEvent_2<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>, crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>;
            inst fn get_OnAnchorsEraseAllCompleted() -> __il::Gc<crate::UnityEngine::Events::UnityEvent_1<crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>;
            inst fn get_OnAnchorsLoadCompleted() -> __il::Gc<crate::UnityEngine::Events::UnityEvent_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>>>;
            inst fn get_Result() -> crate::GlobalNamespace::OVRSpatialAnchor_OperationResult;
            inst fn set_OnAnchorCreateCompleted(value: __il::Gc<crate::UnityEngine::Events::UnityEvent_2<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>, crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>);
            inst fn set_OnAnchorEraseCompleted(value: __il::Gc<crate::UnityEngine::Events::UnityEvent_2<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>, crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>);
            inst fn set_OnAnchorsEraseAllCompleted(value: __il::Gc<crate::UnityEngine::Events::UnityEvent_1<crate::GlobalNamespace::OVRSpatialAnchor_OperationResult>>);
            inst fn set_OnAnchorsLoadCompleted(value: __il::Gc<crate::UnityEngine::Events::UnityEvent_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRSpatialAnchor>>>>>);
            inst fn set_Result(value: crate::GlobalNamespace::OVRSpatialAnchor_OperationResult);
        }
    }
}
