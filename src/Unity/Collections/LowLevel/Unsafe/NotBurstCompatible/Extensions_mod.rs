use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+NotBurstCompatible+Extensions")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe.NotBurstCompatible", "Extensions", feature = "Unity+Collections+LowLevel+Unsafe+NotBurstCompatible+Extensions")]
    class Extensions: __il::Il2CppObject {
        methods {
            static fn AddNBC(buffer: __il::ByRefMut<crate::Unity::Collections::LowLevel::Unsafe::UnsafeAppendBuffer>, value: __il::Gc<__il::Il2CppString>);
            static fn ReadNextNBC(reader: __il::ByRefMut<crate::Unity::Collections::LowLevel::Unsafe::UnsafeAppendBuffer_Reader>, value: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            static fn ToArray<T>(set: crate::Unity::Collections::LowLevel::Unsafe::UnsafeParallelHashSet_1<T>) -> __il::Gc<__il::Il2CppArray<T>>;
            static fn ToBytesNBC(buffer: __il::ByRefMut<crate::Unity::Collections::LowLevel::Unsafe::UnsafeAppendBuffer>) -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
