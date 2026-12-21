use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashMapDisposeJob")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeParallelHashMapDisposeJob", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeParallelHashMapDisposeJob")]
    struct UnsafeParallelHashMapDisposeJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Data: __il::Gc<__il::Il2CppObject>,
            pub Allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
        }
        methods {
            inst fn Execute();
        }
    }
}
