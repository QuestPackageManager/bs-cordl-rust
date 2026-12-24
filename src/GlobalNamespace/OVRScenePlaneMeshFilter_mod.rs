use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRScenePlaneMeshFilter")]
cordl_type! {
    #[il2cpp("", "OVRScenePlaneMeshFilter", feature = "OVRScenePlaneMeshFilter")]
    class OVRScenePlaneMeshFilter: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _meshFilter: __il::Gc<crate::UnityEngine::MeshFilter>,
            pub _mesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub _jobHandle: crate::System::Nullable_1<crate::Unity::Jobs::JobHandle>,
            pub _meshRequested: bool,
            pub _boundary: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector2>,
            pub _triangles: crate::Unity::Collections::NativeArray_1<i32>,
        }
        types {
            #[cfg(feature = "OVRScenePlaneMeshFilter+TriangulateBoundaryJob")]
            pub TriangulateBoundaryJob = crate::GlobalNamespace::OVRScenePlaneMeshFilter_TriangulateBoundaryJob;
        }
        methods {
            ctor fn New();
            inst fn OnDisable();
            inst fn RequestMeshGeneration();
            inst fn ScheduleMeshGeneration();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRScenePlaneMeshFilter+TriangulateBoundaryJob")]
cordl_type! {
    #[il2cpp("", "OVRScenePlaneMeshFilter/TriangulateBoundaryJob", feature = "OVRScenePlaneMeshFilter+TriangulateBoundaryJob")]
    struct OVRScenePlaneMeshFilter_TriangulateBoundaryJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Boundary: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector2>,
            pub Triangles: crate::Unity::Collections::NativeArray_1<i32>,
        }
        types {
            #[cfg(feature = "OVRScenePlaneMeshFilter+TriangulateBoundaryJob+NList")]
            pub NList = crate::GlobalNamespace::OVRScenePlaneMeshFilter_TriangulateBoundaryJob_NList;
        }
        methods {
            static fn Cross(a: crate::UnityEngine::Vector2, b: crate::UnityEngine::Vector2) -> f32;
            inst fn Execute();
            static fn PointInTriangle(p: crate::UnityEngine::Vector2, a: crate::UnityEngine::Vector2, b: crate::UnityEngine::Vector2, c: crate::UnityEngine::Vector2) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRScenePlaneMeshFilter+TriangulateBoundaryJob+NList")]
cordl_type! {
    #[il2cpp("", "OVRScenePlaneMeshFilter/TriangulateBoundaryJob/NList", feature = "OVRScenePlaneMeshFilter+TriangulateBoundaryJob+NList")]
    struct OVRScenePlaneMeshFilter_TriangulateBoundaryJob_NList {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _Count_k__BackingField: i32,
            pub _data: crate::Unity::Collections::NativeArray_1<i32>,
        }
        methods {
            inst fn Dispose();
            inst fn GetAt(index: i32) -> i32;
            inst fn RemoveAt(index: i32);
            inst fn _ctor(capacity: i32, allocator: crate::Unity::Collections::Allocator) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(index: i32) -> i32;
            inst fn set_Count(value: i32);
        }
    }
}
