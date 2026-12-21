use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+ByteQueue")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "ByteQueue", feature = "Org+BouncyCastle+Crypto+Tls+ByteQueue")]
    class ByteQueue: __il::Il2CppObject {
        fields {
            pub databuf: __il::Gc<__il::Il2CppArray<u8>>,
            pub skipped: i32,
            pub available: i32,
            pub readOnlyBuf: bool,
        }
        consts {
            DefaultCapacity: i32 = 1024i32;
        }
        methods {
            inst fn AddData(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, len: i32);
            inst fn CopyTo(output: __il::Gc<crate::System::IO::Stream>, length: i32);
            ctor fn New_0();
            ctor fn New_Il2CppArray_i32_i32_2(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            ctor fn New_i32_1(capacity: i32);
            static fn NextTwoPow(i: i32) -> i32;
            inst fn Read(buf: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, len: i32, skip: i32);
            inst fn ReadFrom(length: i32) -> __il::Gc<crate::System::IO::MemoryStream>;
            inst fn RemoveData_Il2CppArray_i32_i32_i32_1(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32, skip: i32) = "RemoveData";
            inst fn RemoveData_i32_0(i: i32) = "RemoveData";
            inst fn RemoveData_i32_i32_2(len: i32, skip: i32) -> __il::Gc<__il::Il2CppArray<u8>> = "RemoveData";
            inst fn Shrink();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppArray_i32_i32_2(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32) = ".ctor";
            inst fn _ctor_i32_1(capacity: i32) = ".ctor";
            inst fn get_Available() -> i32;
        }
    }
}
