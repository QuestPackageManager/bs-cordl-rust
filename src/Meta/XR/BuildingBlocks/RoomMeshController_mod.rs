use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+BuildingBlocks+RoomMeshController")]
cordl_type! {
    #[il2cpp("Meta.XR.BuildingBlocks", "RoomMeshController", feature = "Meta+XR+BuildingBlocks+RoomMeshController")]
    class RoomMeshController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _meshPrefab: __il::Gc<crate::UnityEngine::GameObject>,
            pub _roomMeshEvent: __il::Gc<crate::Meta::XR::BuildingBlocks::RoomMeshEvent>,
            pub _roomMeshAnchor: __il::Gc<crate::GlobalNamespace::RoomMeshAnchor>,
        }
        methods {
            inst fn Awake();
            inst fn InstantiateRoomMesh(anchor: crate::GlobalNamespace::OVRAnchor, prefab: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn LoadRoomMesh() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New();
            inst fn Start() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn UpdateVolume() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
        }
    }
}
