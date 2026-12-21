use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Buffers+ArrayMemoryPool_1")]
cordl_type! {
    #[il2cpp("System.Buffers", "ArrayMemoryPool`1", feature = "System+Buffers+ArrayMemoryPool_1")]
    class ArrayMemoryPool_1<T>: crate::System::Buffers::MemoryPool_1<T> {
        types {
            #[cfg(feature = "System+Buffers+ArrayMemoryPool_1+ArrayMemoryPoolBuffer")]
            pub ArrayMemoryPoolBuffer = crate::System::Buffers::ArrayMemoryPool_1_ArrayMemoryPoolBuffer<T>;
        }
        methods {
            inst fn Dispose(disposing: bool);
            ctor fn New();
            inst fn Rent(minimumBufferSize: i32) -> __il::Gc<crate::System::Buffers::IMemoryOwner_1<T>>;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Buffers+ArrayMemoryPool_1+ArrayMemoryPoolBuffer")]
cordl_type! {
    #[il2cpp("System.Buffers", "ArrayMemoryPool`1/ArrayMemoryPoolBuffer", feature = "System+Buffers+ArrayMemoryPool_1+ArrayMemoryPoolBuffer")]
    class ArrayMemoryPool_1_ArrayMemoryPoolBuffer<T>: __il::Il2CppObject {
        implements {
            crate::System::Buffers::IMemoryOwner_1<T>,
            crate::System::IDisposable,
        }
        fields {
            pub _array: __il::Gc<__il::Il2CppArray<T>>,
        }
        methods {
            inst fn Dispose();
            ctor fn New(_cordl_size: i32);
            inst fn _ctor(_cordl_size: i32) = ".ctor";
            inst fn get_Memory() -> crate::System::Memory_1<T>;
        }
    }
}
