use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+BufferOffsetSize")]
cordl_type! {
    #[il2cpp("System.Net", "BufferOffsetSize", feature = "System+Net+BufferOffsetSize")]
    class BufferOffsetSize: __il::Il2CppObject {
        fields {
            pub Buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub Offset: i32,
            pub Size: i32,
        }
        methods {
            ctor fn New__cordl_bool1(buffer: __il::Gc<__il::Il2CppArray<u8>>, copyBuffer: bool);
            ctor fn New_i32_i32__cordl_bool0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, copyBuffer: bool);
            inst fn _ctor__cordl_bool1(buffer: __il::Gc<__il::Il2CppArray<u8>>, copyBuffer: bool) = ".ctor";
            inst fn _ctor_i32_i32__cordl_bool0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, copyBuffer: bool) = ".ctor";
        }
    }
}
