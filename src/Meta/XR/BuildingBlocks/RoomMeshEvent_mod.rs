use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+BuildingBlocks+RoomMeshEvent")]
cordl_type! {
    #[il2cpp("Meta.XR.BuildingBlocks", "RoomMeshEvent", feature = "Meta+XR+BuildingBlocks+RoomMeshEvent")]
    class RoomMeshEvent: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub OnRoomMeshLoadCompleted: __il::Gc<crate::UnityEngine::Events::UnityEvent_1<__il::Gc<crate::UnityEngine::MeshFilter>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
