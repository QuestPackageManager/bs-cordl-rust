use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRMeshJobs")]
cordl_type! {
    #[il2cpp("", "OVRMeshJobs", feature = "OVRMeshJobs")]
    class OVRMeshJobs: __il::Il2CppObject {
        types {
            #[cfg(feature = "OVRMeshJobs+NativeArrayHelper_1")]
            pub NativeArrayHelper_1<T> = crate::GlobalNamespace::OVRMeshJobs_NativeArrayHelper_1<T>;
            #[cfg(feature = "OVRMeshJobs+TransformToUnitySpaceJob")]
            pub TransformToUnitySpaceJob = crate::GlobalNamespace::OVRMeshJobs_TransformToUnitySpaceJob;
            #[cfg(feature = "OVRMeshJobs+TransformTrianglesJob")]
            pub TransformTrianglesJob = crate::GlobalNamespace::OVRMeshJobs_TransformTrianglesJob;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRMeshJobs+NativeArrayHelper_1")]
cordl_type! {
    #[il2cpp("", "OVRMeshJobs/NativeArrayHelper`1", feature = "OVRMeshJobs+NativeArrayHelper_1")]
    struct OVRMeshJobs_NativeArrayHelper_1<T> {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub UnityNativeArray: crate::Unity::Collections::NativeArray_1<T>,
            pub _handle: crate::System::Runtime::InteropServices::GCHandle,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(ovrArray: __il::Gc<__il::Il2CppArray<T>>, length: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRMeshJobs+TransformToUnitySpaceJob")]
cordl_type! {
    #[il2cpp("", "OVRMeshJobs/TransformToUnitySpaceJob", feature = "OVRMeshJobs+TransformToUnitySpaceJob")]
    struct OVRMeshJobs_TransformToUnitySpaceJob {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub Vertices: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector3>,
            pub Normals: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector3>,
            pub UV: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector2>,
            pub BoneWeights: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::BoneWeight>,
            pub MeshVerticesPosition: crate::Unity::Collections::NativeArray_1<crate::GlobalNamespace::OVRPlugin_Vector3f>,
            pub MeshNormals: crate::Unity::Collections::NativeArray_1<crate::GlobalNamespace::OVRPlugin_Vector3f>,
            pub MeshUV: crate::Unity::Collections::NativeArray_1<crate::GlobalNamespace::OVRPlugin_Vector2f>,
            pub MeshBoneWeights: crate::Unity::Collections::NativeArray_1<crate::GlobalNamespace::OVRPlugin_Vector4f>,
            pub MeshBoneIndices: crate::Unity::Collections::NativeArray_1<crate::GlobalNamespace::OVRPlugin_Vector4s>,
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
#[cfg(feature = "cordl_class_OVRMeshJobs+TransformTrianglesJob")]
cordl_type! {
    #[il2cpp("", "OVRMeshJobs/TransformTrianglesJob", feature = "OVRMeshJobs+TransformTrianglesJob")]
    struct OVRMeshJobs_TransformTrianglesJob {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub Triangles: crate::Unity::Collections::NativeArray_1<u32>,
            pub MeshIndices: crate::Unity::Collections::NativeArray_1<i16>,
            pub NumIndices: i32,
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
