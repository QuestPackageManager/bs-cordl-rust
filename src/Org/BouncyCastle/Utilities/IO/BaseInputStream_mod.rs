use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+IO+BaseInputStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.IO", "BaseInputStream", feature = "Org+BouncyCastle+Utilities+IO+BaseInputStream")]
    class BaseInputStream: crate::System::IO::Stream, contract = BaseInputStream_Methods {
        fields {
            pub closed: bool,
        }
        methods {
            virtual(21) fn Close();
            inst fn Flush();
            ctor fn New();
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            inst fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            inst fn SetLength(value: i64);
            inst fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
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
