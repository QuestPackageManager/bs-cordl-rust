use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+IO+BaseOutputStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.IO", "BaseOutputStream", feature = "Org+BouncyCastle+Utilities+IO+BaseOutputStream")]
    class BaseOutputStream: crate::System::IO::Stream, contract = BaseOutputStream_Methods {
        fields {
            pub closed: bool,
        }
        methods {
            virtual(21) fn Close();
            virtual(23) fn Flush();
            ctor fn New();
            inst fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            inst fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            inst fn SetLength(value: i64);
            virtual(40) fn WriteByte(b: u8);
            virtual(42) fn Write_Il2CppArray1(buffer: __il::Gc<__il::Il2CppArray<u8>>) = "Write";
            virtual(38) fn Write_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) = "Write";
            inst fn _ctor() = ".ctor";
            inst fn get_CanRead() -> bool;
            inst fn get_CanSeek() -> bool;
            inst fn get_CanWrite() -> bool;
            inst fn get_Length() -> i64;
            inst fn get_Position() -> i64;
            inst fn set_Position(value: i64);
        }
    }
}
