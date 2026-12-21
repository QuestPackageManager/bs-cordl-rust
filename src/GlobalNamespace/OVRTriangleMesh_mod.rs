use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRTriangleMesh")]
cordl_type! {
    #[il2cpp("", "OVRTriangleMesh", feature = "OVRTriangleMesh")]
    struct OVRTriangleMesh {
        implements {
            crate::GlobalNamespace::IOVRAnchorComponent_1<crate::GlobalNamespace::OVRTriangleMesh>,
            crate::System::IEquatable_1<crate::GlobalNamespace::OVRTriangleMesh>,
        }
        fields {
            pub _Handle_k__BackingField: u64,
        }
        types {
            #[cfg(feature = "OVRTriangleMesh+FlipTriangleWindingJob")]
            pub FlipTriangleWindingJob = crate::GlobalNamespace::OVRTriangleMesh_FlipTriangleWindingJob;
            #[cfg(feature = "OVRTriangleMesh+GetMeshJob")]
            pub GetMeshJob = crate::GlobalNamespace::OVRTriangleMesh_GetMeshJob;
            #[cfg(feature = "OVRTriangleMesh+NegateXJob")]
            pub NegateXJob = crate::GlobalNamespace::OVRTriangleMesh_NegateXJob;
            #[cfg(feature = "OVRTriangleMesh+Triangle")]
            pub Triangle = crate::GlobalNamespace::OVRTriangleMesh_Triangle;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_OVRTriangleMesh0(other: crate::GlobalNamespace::OVRTriangleMesh) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn IOVRAnchorComponent_OVRTriangleMesh__FromAnchor(anchor: crate::GlobalNamespace::OVRAnchor) -> crate::GlobalNamespace::OVRTriangleMesh = "IOVRAnchorComponent<OVRTriangleMesh>.FromAnchor";
            inst fn IOVRAnchorComponent_OVRTriangleMesh__SetEnabledAsync(enabled: bool, timeout: f64) -> crate::GlobalNamespace::OVRTask_1<bool> = "IOVRAnchorComponent<OVRTriangleMesh>.SetEnabledAsync";
            inst fn IOVRAnchorComponent_OVRTriangleMesh__get_Handle() -> u64 = "IOVRAnchorComponent<OVRTriangleMesh>.get_Handle";
            inst fn IOVRAnchorComponent_OVRTriangleMesh__get_Type() -> crate::GlobalNamespace::OVRPlugin_SpaceComponentType = "IOVRAnchorComponent<OVRTriangleMesh>.get_Type";
            inst fn ScheduleGetMeshJob(positions: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector3>, indices: crate::Unity::Collections::NativeArray_1<i32>, dependencies: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TryGetCounts(vertexCount: __il::ByRefMut<i32>, triangleCount: __il::ByRefMut<i32>) -> bool;
            inst fn TryGetMesh(positions: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector3>, indices: crate::Unity::Collections::NativeArray_1<i32>) -> bool;
            inst fn TryGetMeshRawUntransformed(positions: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector3>, indices: crate::Unity::Collections::NativeArray_1<i32>) -> bool;
            inst fn _ctor(anchor: crate::GlobalNamespace::OVRAnchor) = ".ctor";
            inst fn get_Handle() -> u64;
            inst fn get_IsEnabled() -> bool;
            inst fn get_IsNull() -> bool;
            inst fn get_Type() -> crate::GlobalNamespace::OVRPlugin_SpaceComponentType;
            static fn op_Equality(lhs: crate::GlobalNamespace::OVRTriangleMesh, rhs: crate::GlobalNamespace::OVRTriangleMesh) -> bool;
            static fn op_Inequality(lhs: crate::GlobalNamespace::OVRTriangleMesh, rhs: crate::GlobalNamespace::OVRTriangleMesh) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_OVRTriangleMesh+FlipTriangleWindingJob")]
cordl_type! {
    #[il2cpp("", "OVRTriangleMesh/FlipTriangleWindingJob", feature = "OVRTriangleMesh+FlipTriangleWindingJob")]
    struct OVRTriangleMesh_FlipTriangleWindingJob {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub Triangles: crate::Unity::Collections::NativeArray_1<crate::GlobalNamespace::OVRTriangleMesh_Triangle>,
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
#[cfg(feature = "cordl_class_OVRTriangleMesh+GetMeshJob")]
cordl_type! {
    #[il2cpp("", "OVRTriangleMesh/GetMeshJob", feature = "OVRTriangleMesh+GetMeshJob")]
    struct OVRTriangleMesh_GetMeshJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Space: u64,
            pub Positions: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector3>,
            pub Indices: crate::Unity::Collections::NativeArray_1<i32>,
        }
        methods {
            inst fn Execute();
        }
    }
}
#[cfg(feature = "cordl_class_OVRTriangleMesh+NegateXJob")]
cordl_type! {
    #[il2cpp("", "OVRTriangleMesh/NegateXJob", feature = "OVRTriangleMesh+NegateXJob")]
    struct OVRTriangleMesh_NegateXJob {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub Positions: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector3>,
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
#[cfg(feature = "cordl_class_OVRTriangleMesh+Triangle")]
cordl_type! {
    #[il2cpp("", "OVRTriangleMesh/Triangle", feature = "OVRTriangleMesh+Triangle")]
    struct OVRTriangleMesh_Triangle {
        fields {
            pub A: i32,
            pub B: i32,
            pub C: i32,
        }
    }
}
