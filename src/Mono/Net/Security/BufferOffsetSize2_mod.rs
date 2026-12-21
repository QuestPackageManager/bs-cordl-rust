use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Net+Security+BufferOffsetSize2")]
cordl_type! {
    #[il2cpp("Mono.Net.Security", "BufferOffsetSize2", feature = "Mono+Net+Security+BufferOffsetSize2")]
    class BufferOffsetSize2: crate::Mono::Net::Security::BufferOffsetSize {
        fields {
            pub InitialSize: i32,
        }
        methods {
            inst fn AppendData(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32);
            inst fn MakeRoom(_cordl_size: i32);
            ctor fn New(_cordl_size: i32);
            inst fn Reset();
            inst fn _ctor(_cordl_size: i32) = ".ctor";
        }
    }
}
