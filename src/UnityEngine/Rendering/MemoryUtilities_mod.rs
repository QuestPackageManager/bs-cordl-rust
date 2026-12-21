use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+MemoryUtilities")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "MemoryUtilities", feature = "UnityEngine+Rendering+MemoryUtilities")]
    class MemoryUtilities: __il::Il2CppObject {
        methods {
            static fn Free<T>(p: __il::Gc<__il::Il2CppObject>, allocator: crate::Unity::Collections::Allocator);
            static fn Malloc<T>(count: i32, allocator: crate::Unity::Collections::Allocator) -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
