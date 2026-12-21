use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Net+Security+BufferOffsetSize")]
cordl_type! {
    #[il2cpp("Mono.Net.Security", "BufferOffsetSize", feature = "Mono+Net+Security+BufferOffsetSize")]
    class BufferOffsetSize: __il::Il2CppObject {
        fields {
            pub Buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub Offset: i32,
            pub Size: i32,
            pub TotalBytes: i32,
            pub Complete: bool,
        }
        methods {
            ctor fn New(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32) = ".ctor";
            inst fn get_EndOffset() -> i32;
            inst fn get_Remaining() -> i32;
        }
    }
}
