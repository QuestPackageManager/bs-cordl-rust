use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+UnmanagedArray_1")]
cordl_type! {
    #[il2cpp("Unity.Collections", "UnmanagedArray`1", feature = "Unity+Collections+UnmanagedArray_1")]
    struct UnmanagedArray_1<T> {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_pointer: crate::System::IntPtr,
            pub m_length: i32,
            pub m_allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
        }
        methods {
            inst fn Dispose();
            inst fn GetUnsafePointer() -> __il::Gc<__il::Il2CppObject>;
            inst fn _ctor(length: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) = ".ctor";
            inst fn get_Item(index: i32) -> T as __il::ByRefMut<T>;
            inst fn get_Length() -> i32;
        }
    }
}
