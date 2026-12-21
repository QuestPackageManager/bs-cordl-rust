use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+FindDrawInstancesJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "FindDrawInstancesJob", feature = "UnityEngine+Rendering+FindDrawInstancesJob")]
    struct FindDrawInstancesJob {
        implements {
            crate::Unity::Jobs::IJobParallelForBatch,
        }
        fields {
            pub instancesSorted: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>,
            pub drawInstances: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::DrawInstance>,
            pub outDrawInstanceIndicesWriter: crate::Unity::Collections::NativeList_1_ParallelWriter<i32>,
        }
        consts {
            k_BatchSize: i32 = 128i32;
        }
        methods {
            inst fn Execute(startIndex: i32, count: i32);
        }
    }
}
