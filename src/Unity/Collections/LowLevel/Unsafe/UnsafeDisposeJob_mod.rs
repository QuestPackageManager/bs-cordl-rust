use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeDisposeJob")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeDisposeJob", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeDisposeJob")]
    struct UnsafeDisposeJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub Ptr: __il::Gc<__il::Il2CppObject>,
            pub Allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
        }
        methods {
            inst fn Execute();
        }
    }
}
