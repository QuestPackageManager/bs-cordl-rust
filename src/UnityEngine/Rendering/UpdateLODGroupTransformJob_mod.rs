use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UpdateLODGroupTransformJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "UpdateLODGroupTransformJob", feature = "UnityEngine+Rendering+UpdateLODGroupTransformJob")]
    struct UpdateLODGroupTransformJob {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub lodGroupDataHash: crate::Unity::Collections::NativeParallelHashMap_2<i32, crate::UnityEngine::Rendering::GPUInstanceIndex>,
            pub lodGroupIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
            pub worldSpaceReferencePoints: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector3>,
            pub worldSpaceSizes: crate::Unity::Collections::NativeArray_1<f32>,
            pub requiresGPUUpload: bool,
            pub supportDitheringCrossFade: bool,
            pub lodGroupData: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupData>,
            pub lodGroupCullingData: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupCullingData>,
            pub atomicUpdateCount: crate::Unity::Collections::LowLevel::Unsafe::UnsafeAtomicCounter32,
        }
        consts {
            k_BatchSize: i32 = 256i32;
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
