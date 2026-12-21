use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+AsyncTerrainToMeshRequest")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "AsyncTerrainToMeshRequest", feature = "UnityEngine+Rendering+UnifiedRayTracing+AsyncTerrainToMeshRequest")]
    struct AsyncTerrainToMeshRequest {
        fields {
            pub m_JobHandle: crate::Unity::Jobs::JobHandle,
            pub m_Job: crate::UnityEngine::Rendering::UnifiedRayTracing::ComputeTerrainMeshJob,
        }
        methods {
            inst fn GetMesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            inst fn TriangleIndicesWithoutHoles() -> __il::Gc<crate::System::Collections::Generic::List_1<i32>>;
            inst fn WaitForCompletion();
            inst fn _ctor(job: crate::UnityEngine::Rendering::UnifiedRayTracing::ComputeTerrainMeshJob, jobHandle: crate::Unity::Jobs::JobHandle) = ".ctor";
            inst fn get_done() -> bool;
        }
    }
}
