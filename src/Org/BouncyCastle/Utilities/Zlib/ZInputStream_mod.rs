use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Zlib+ZInputStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Zlib", "ZInputStream", feature = "Org+BouncyCastle+Utilities+Zlib+ZInputStream")]
    class ZInputStream: crate::System::IO::Stream {
        fields {
            pub z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>,
            pub flushLevel: i32,
            pub buf: __il::Gc<__il::Il2CppArray<u8>>,
            pub buf1: __il::Gc<__il::Il2CppArray<u8>>,
            pub compress: bool,
            pub input: __il::Gc<crate::System::IO::Stream>,
            pub closed: bool,
            pub nomoreinput: bool,
        }
        consts {
            BufferSize: i32 = 4096i32;
        }
        methods {
            virtual(21) fn Close();
            inst fn Flush();
            static fn GetDefaultZStream(nowrap: bool) -> __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>;
            ctor fn New_Stream0(input: __il::Gc<crate::System::IO::Stream>);
            ctor fn New_ZStream2(input: __il::Gc<crate::System::IO::Stream>, z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>);
            ctor fn New__cordl_bool1(input: __il::Gc<crate::System::IO::Stream>, nowrap: bool);
            ctor fn New_i32_3(input: __il::Gc<crate::System::IO::Stream>, level: i32);
            ctor fn New_i32__cordl_bool4(input: __il::Gc<crate::System::IO::Stream>, level: i32, nowrap: bool);
            virtual(35) fn Read(b: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32) -> i32;
            virtual(37) fn ReadByte() -> i32;
            inst fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            inst fn SetLength(value: i64);
            inst fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            inst fn _ctor_Stream0(input: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn _ctor_ZStream2(input: __il::Gc<crate::System::IO::Stream>, z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>) = ".ctor";
            inst fn _ctor__cordl_bool1(input: __il::Gc<crate::System::IO::Stream>, nowrap: bool) = ".ctor";
            inst fn _ctor_i32_3(input: __il::Gc<crate::System::IO::Stream>, level: i32) = ".ctor";
            inst fn _ctor_i32__cordl_bool4(input: __il::Gc<crate::System::IO::Stream>, level: i32, nowrap: bool) = ".ctor";
            inst fn get_CanRead() -> bool;
            inst fn get_CanSeek() -> bool;
            inst fn get_CanWrite() -> bool;
            virtual(42) fn get_FlushMode() -> i32;
            inst fn get_Length() -> i64;
            inst fn get_Position() -> i64;
            virtual(44) fn get_TotalIn() -> i64;
            virtual(45) fn get_TotalOut() -> i64;
            virtual(43) fn set_FlushMode(value: i32);
            inst fn set_Position(value: i64);
        }
    }
}
