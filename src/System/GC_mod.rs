use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+GC")]
cordl_type! {
    #[il2cpp("System", "GC", feature = "System+GC")]
    class GC: __il::Il2CppObject {
        methods {
            static fn Collect();
            static fn CollectionCount(generation: i32) -> i32;
            static fn GetCollectionCount(generation: i32) -> i32;
            static fn GetMaxGeneration() -> i32;
            static fn GetMemoryInfo(highMemLoadThreshold: __il::ByRefMut<u32>, totalPhysicalMem: __il::ByRefMut<u64>, lastRecordedMemLoad: __il::ByRefMut<u32>, lastRecordedHeapSize: __il::ByRefMut<crate::System::UIntPtr>, lastRecordedFragmentation: __il::ByRefMut<crate::System::UIntPtr>);
            static fn GetTotalMemory(forceFullCollection: bool) -> i64;
            static fn InternalCollect(generation: i32);
            static fn KeepAlive(obj: __il::Gc<__il::Il2CppObject>);
            static fn ReRegisterForFinalize(obj: __il::Gc<__il::Il2CppObject>);
            static fn SuppressFinalize(obj: __il::Gc<__il::Il2CppObject>);
            static fn _ReRegisterForFinalize(o: __il::Gc<__il::Il2CppObject>);
            static fn _SuppressFinalize(o: __il::Gc<__il::Il2CppObject>);
            static fn get_MaxGeneration() -> i32;
            static fn get_ephemeron_tombstone() -> __il::Gc<__il::Il2CppObject>;
            static fn register_ephemeron_array(array: __il::Gc<__il::Il2CppArray<crate::System::Runtime::CompilerServices::Ephemeron>>);
        }
    }
}
