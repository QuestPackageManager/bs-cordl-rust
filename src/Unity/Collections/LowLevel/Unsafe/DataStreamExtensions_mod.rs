use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+DataStreamExtensions")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "DataStreamExtensions", feature = "Unity+Collections+LowLevel+Unsafe+DataStreamExtensions")]
    class DataStreamExtensions: __il::Il2CppObject {
        methods {
            static fn Create(data: __il::Gc<__il::Il2CppObject>, length: i32) -> crate::Unity::Collections::DataStreamWriter;
            static fn GetUnsafeReadOnlyPtr(reader: __il::ByRefMut<crate::Unity::Collections::DataStreamReader>) -> __il::Gc<__il::Il2CppObject>;
            static fn ReadBytesUnsafe(reader: __il::ByRefMut<crate::Unity::Collections::DataStreamReader>, data: __il::Gc<__il::Il2CppObject>, length: i32);
            static fn ReadFixedStringUnsafe(reader: __il::ByRefMut<crate::Unity::Collections::DataStreamReader>, data: __il::Gc<__il::Il2CppObject>, maxLength: i32) -> u16;
            static fn ReadPackedFixedStringDeltaUnsafe(reader: __il::ByRefMut<crate::Unity::Collections::DataStreamReader>, data: __il::Gc<__il::Il2CppObject>, maxLength: i32, baseData: __il::Gc<__il::Il2CppObject>, baseLength: u16, model: crate::Unity::Collections::StreamCompressionModel) -> u16;
            static fn WriteBytesUnsafe(writer: __il::ByRefMut<crate::Unity::Collections::DataStreamWriter>, data: __il::Gc<__il::Il2CppObject>, bytes: i32) -> bool;
        }
    }
}
