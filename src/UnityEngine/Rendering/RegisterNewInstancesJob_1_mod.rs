use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RegisterNewInstancesJob_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RegisterNewInstancesJob`1", feature = "UnityEngine+Rendering+RegisterNewInstancesJob_1")]
    struct RegisterNewInstancesJob_1<T> {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub instanceIDs: crate::Unity::Collections::NativeArray_1<i32>,
            pub batchIDs: crate::Unity::Collections::NativeArray_1<T>,
            pub hashMap: crate::Unity::Collections::NativeParallelHashMap_2_ParallelWriter<i32, T>,
        }
        consts {
            k_BatchSize: i32 = 128i32;
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
