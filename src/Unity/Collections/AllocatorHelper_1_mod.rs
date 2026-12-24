use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+AllocatorHelper_1")]
cordl_type! {
    #[il2cpp("Unity.Collections", "AllocatorHelper`1", feature = "Unity+Collections+AllocatorHelper_1")]
    struct AllocatorHelper_1<T> {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_allocator: __il::Gc<__il::Il2CppObject>,
            pub m_backingAllocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
        }
        methods {
            inst fn Dispose();
            inst fn _ctor(backingAllocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle, isGlobal: bool, globalIndex: i32) = ".ctor";
            inst fn get_Allocator() -> T as __il::ByRefMut<T>;
        }
    }
}
