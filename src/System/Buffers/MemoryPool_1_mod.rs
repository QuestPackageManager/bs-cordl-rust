use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Buffers+MemoryPool_1")]
cordl_type! {
    #[il2cpp("System.Buffers", "MemoryPool`1", feature = "System+Buffers+MemoryPool_1")]
    class MemoryPool_1<T>: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        methods {
            inst fn Dispose_0() = "Dispose";
            virtual(6) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            ctor fn New();
            virtual(5) fn Rent(minBufferSize: i32) -> __il::Gc<crate::System::Buffers::IMemoryOwner_1<T>>;
            inst fn _ctor() = ".ctor";
            static fn get_Shared() -> __il::Gc<crate::System::Buffers::MemoryPool_1<T>>;
        }
    }
}
