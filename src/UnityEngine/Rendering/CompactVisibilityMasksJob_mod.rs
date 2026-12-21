use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CompactVisibilityMasksJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CompactVisibilityMasksJob", feature = "UnityEngine+Rendering+CompactVisibilityMasksJob")]
    struct CompactVisibilityMasksJob {
        implements {
            crate::Unity::Jobs::IJobParallelForBatch,
        }
        fields {
            pub rendererVisibilityMasks: crate::Unity::Collections::NativeArray_1<u8>,
            pub compactedVisibilityMasks: crate::UnityEngine::Rendering::ParallelBitArray,
        }
        consts {
            k_BatchSize: i32 = 64i32;
        }
        methods {
            inst fn Execute(startIndex: i32, count: i32);
        }
    }
}
