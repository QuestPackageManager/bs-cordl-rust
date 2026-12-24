use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSceneVolumeMeshFilter")]
cordl_type! {
    #[il2cpp("", "OVRSceneVolumeMeshFilter", feature = "OVRSceneVolumeMeshFilter")]
    class OVRSceneVolumeMeshFilter: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _IsCompleted_k__BackingField: bool,
            pub _mesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub _meshFilter: __il::Gc<crate::UnityEngine::MeshFilter>,
        }
        types {
            #[cfg(feature = "OVRSceneVolumeMeshFilter+BakeMeshJob")]
            pub BakeMeshJob = crate::GlobalNamespace::OVRSceneVolumeMeshFilter_BakeMeshJob;
            #[cfg(feature = "OVRSceneVolumeMeshFilter+GetTriangleMeshCountsJob")]
            pub GetTriangleMeshCountsJob = crate::GlobalNamespace::OVRSceneVolumeMeshFilter_GetTriangleMeshCountsJob;
            #[cfg(feature = "OVRSceneVolumeMeshFilter+GetTriangleMeshJob")]
            pub GetTriangleMeshJob = crate::GlobalNamespace::OVRSceneVolumeMeshFilter_GetTriangleMeshJob;
            #[cfg(feature = "OVRSceneVolumeMeshFilter+PopulateMeshDataJob")]
            pub PopulateMeshDataJob = crate::GlobalNamespace::OVRSceneVolumeMeshFilter_PopulateMeshDataJob;
        }
        methods {
            inst fn CreateVolumeMesh() -> __il::Gc<crate::System::Collections::IEnumerator>;
            static fn IsJobDone(job: crate::Unity::Jobs::JobHandle) -> bool;
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_IsCompleted() -> bool;
            inst fn set_IsCompleted(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_OVRSceneVolumeMeshFilter+BakeMeshJob")]
cordl_type! {
    #[il2cpp("", "OVRSceneVolumeMeshFilter/BakeMeshJob", feature = "OVRSceneVolumeMeshFilter+BakeMeshJob")]
    struct OVRSceneVolumeMeshFilter_BakeMeshJob {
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
#[cfg(feature = "cordl_class_OVRSceneVolumeMeshFilter+GetTriangleMeshCountsJob")]
cordl_type! {
    #[il2cpp("", "OVRSceneVolumeMeshFilter/GetTriangleMeshCountsJob", feature = "OVRSceneVolumeMeshFilter+GetTriangleMeshCountsJob")]
    struct OVRSceneVolumeMeshFilter_GetTriangleMeshCountsJob {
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
#[cfg(feature = "cordl_class_OVRSceneVolumeMeshFilter+GetTriangleMeshJob")]
cordl_type! {
    #[il2cpp("", "OVRSceneVolumeMeshFilter/GetTriangleMeshJob", feature = "OVRSceneVolumeMeshFilter+GetTriangleMeshJob")]
    struct OVRSceneVolumeMeshFilter_GetTriangleMeshJob {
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
#[cfg(feature = "cordl_class_OVRSceneVolumeMeshFilter+PopulateMeshDataJob")]
cordl_type! {
    #[il2cpp("", "OVRSceneVolumeMeshFilter/PopulateMeshDataJob", feature = "OVRSceneVolumeMeshFilter+PopulateMeshDataJob")]
    struct OVRSceneVolumeMeshFilter_PopulateMeshDataJob {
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
