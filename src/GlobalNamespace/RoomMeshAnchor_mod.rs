use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RoomMeshAnchor")]
cordl_type! {
    #[il2cpp("", "RoomMeshAnchor", feature = "RoomMeshAnchor")]
    class RoomMeshAnchor: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _IsCompleted_k__BackingField: bool,
            pub _anchor: crate::GlobalNamespace::OVRAnchor,
            pub _labels: crate::GlobalNamespace::OVRSemanticLabels,
            pub _triangleMeshComponent: crate::GlobalNamespace::OVRTriangleMesh,
            pub _mesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub _meshFilter: __il::Gc<crate::UnityEngine::MeshFilter>,
        }
        types {
            #[cfg(feature = "RoomMeshAnchor+BakeMeshJob")]
            pub BakeMeshJob = crate::GlobalNamespace::RoomMeshAnchor_BakeMeshJob;
            #[cfg(feature = "RoomMeshAnchor+GetTriangleMeshCountsJob")]
            pub GetTriangleMeshCountsJob = crate::GlobalNamespace::RoomMeshAnchor_GetTriangleMeshCountsJob;
            #[cfg(feature = "RoomMeshAnchor+GetTriangleMeshJob")]
            pub GetTriangleMeshJob = crate::GlobalNamespace::RoomMeshAnchor_GetTriangleMeshJob;
            #[cfg(feature = "RoomMeshAnchor+PopulateMeshDataJob")]
            pub PopulateMeshDataJob = crate::GlobalNamespace::RoomMeshAnchor_PopulateMeshDataJob;
        }
        methods {
            inst fn Awake();
            inst fn EnableComponent<T>() -> __il::Gc<crate::System::Threading::Tasks::Task_1<T>>;
            inst fn GenerateRoomMesh() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn Initialize(anchor: crate::GlobalNamespace::OVRAnchor);
            inst fn IsComponentEnabled<T>() -> bool;
            static fn IsJobDone(job: crate::Unity::Jobs::JobHandle) -> bool;
            ctor fn New();
            inst fn OnDestroy();
            inst fn TryUpdateTransform() -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_IsCompleted() -> bool;
            inst fn get_Valid() -> bool;
            inst fn set_IsCompleted(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_RoomMeshAnchor+BakeMeshJob")]
cordl_type! {
    #[il2cpp("", "RoomMeshAnchor/BakeMeshJob", feature = "RoomMeshAnchor+BakeMeshJob")]
    struct RoomMeshAnchor_BakeMeshJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub MeshID: i32,
            pub Convex: bool,
        }
        methods {
            inst fn Execute();
        }
    }
}
#[cfg(feature = "cordl_class_RoomMeshAnchor+GetTriangleMeshCountsJob")]
cordl_type! {
    #[il2cpp("", "RoomMeshAnchor/GetTriangleMeshCountsJob", feature = "RoomMeshAnchor+GetTriangleMeshCountsJob")]
    struct RoomMeshAnchor_GetTriangleMeshCountsJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Space: crate::GlobalNamespace::OVRSpace,
            pub Results: crate::Unity::Collections::NativeArray_1<i32>,
        }
        methods {
            inst fn Execute();
        }
    }
}
#[cfg(feature = "cordl_class_RoomMeshAnchor+GetTriangleMeshJob")]
cordl_type! {
    #[il2cpp("", "RoomMeshAnchor/GetTriangleMeshJob", feature = "RoomMeshAnchor+GetTriangleMeshJob")]
    struct RoomMeshAnchor_GetTriangleMeshJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Space: crate::GlobalNamespace::OVRSpace,
            pub Vertices: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector3>,
            pub Triangles: crate::Unity::Collections::NativeArray_1<i32>,
        }
        methods {
            inst fn Execute();
        }
    }
}
#[cfg(feature = "cordl_class_RoomMeshAnchor+PopulateMeshDataJob")]
cordl_type! {
    #[il2cpp("", "RoomMeshAnchor/PopulateMeshDataJob", feature = "RoomMeshAnchor+PopulateMeshDataJob")]
    struct RoomMeshAnchor_PopulateMeshDataJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Vertices: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector3>,
            pub Triangles: crate::Unity::Collections::NativeArray_1<i32>,
            pub MeshData: crate::UnityEngine::Mesh_MeshData,
        }
        methods {
            inst fn Execute();
        }
    }
}
