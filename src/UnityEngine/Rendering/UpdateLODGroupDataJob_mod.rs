use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UpdateLODGroupDataJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "UpdateLODGroupDataJob", feature = "UnityEngine+Rendering+UpdateLODGroupDataJob")]
    struct UpdateLODGroupDataJob {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub lodGroupInstances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUInstanceIndex>,
            pub inputData: crate::UnityEngine::Rendering::GPUDrivenLODGroupData,
            pub supportDitheringCrossFade: bool,
            pub lodGroupsData: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::LODGroupData>,
            pub lodGroupsCullingData: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::LODGroupCullingData>,
            pub rendererCount: crate::Unity::Collections::LowLevel::Unsafe::UnsafeAtomicCounter32,
        }
        consts {
            k_BatchSize: i32 = 256i32;
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
