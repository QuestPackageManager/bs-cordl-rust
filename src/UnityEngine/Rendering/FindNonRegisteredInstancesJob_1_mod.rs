use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+FindNonRegisteredInstancesJob_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "FindNonRegisteredInstancesJob`1", feature = "UnityEngine+Rendering+FindNonRegisteredInstancesJob_1")]
    struct FindNonRegisteredInstancesJob_1<T> {
        implements {
            crate::Unity::Jobs::IJobParallelForBatch,
        }
        fields {
            pub instanceIDs: crate::Unity::Collections::NativeArray_1<i32>,
            pub hashMap: crate::Unity::Collections::NativeParallelHashMap_2<i32, T>,
            pub outInstancesWriter: crate::Unity::Collections::NativeList_1_ParallelWriter<i32>,
        }
        consts {
            k_BatchSize: i32 = 128i32;
        }
        methods {
            inst fn Execute(startIndex: i32, count: i32);
        }
    }
}
