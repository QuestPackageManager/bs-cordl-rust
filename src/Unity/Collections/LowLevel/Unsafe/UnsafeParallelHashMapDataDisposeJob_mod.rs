use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashMapDataDisposeJob"
)]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeParallelHashMapDataDisposeJob", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashMapDataDisposeJob")]
    struct UnsafeParallelHashMapDataDisposeJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Data: crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashMapDataDispose,
        }
        methods {
            inst fn Execute();
        }
    }
}
