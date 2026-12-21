use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Zlib+ZOutputStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Zlib", "ZOutputStream", feature = "Org+BouncyCastle+Utilities+Zlib+ZOutputStream")]
    class ZOutputStream: crate::System::IO::Stream {
        fields {
            pub z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>,
            pub flushLevel: i32,
            pub buf: __il::Gc<__il::Il2CppArray<u8>>,
            pub buf1: __il::Gc<__il::Il2CppArray<u8>>,
            pub compress: bool,
            pub output: __il::Gc<crate::System::IO::Stream>,
            pub closed: bool,
        }
        consts {
            BufferSize: i32 = 4096i32;
        }
        methods {
            virtual(21) fn Close();
            inst fn DoClose();
            virtual(42) fn End();
            virtual(43) fn Finish();
            virtual(23) fn Flush();
            static fn GetDefaultZStream(nowrap: bool) -> __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>;
            ctor fn New_Stream0(output: __il::Gc<crate::System::IO::Stream>);
            ctor fn New_ZStream2(output: __il::Gc<crate::System::IO::Stream>, z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>);
            ctor fn New__cordl_bool1(output: __il::Gc<crate::System::IO::Stream>, nowrap: bool);
            ctor fn New_i32_3(output: __il::Gc<crate::System::IO::Stream>, level: i32);
            ctor fn New_i32__cordl_bool4(output: __il::Gc<crate::System::IO::Stream>, level: i32, nowrap: bool);
            inst fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            inst fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            inst fn SetLength(value: i64);
            virtual(38) fn Write(b: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32);
            virtual(40) fn WriteByte(b: u8);
            inst fn _ctor_Stream0(output: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn _ctor_ZStream2(output: __il::Gc<crate::System::IO::Stream>, z: __il::Gc<crate::Org::BouncyCastle::Utilities::Zlib::ZStream>) = ".ctor";
            inst fn _ctor__cordl_bool1(output: __il::Gc<crate::System::IO::Stream>, nowrap: bool) = ".ctor";
            inst fn _ctor_i32_3(output: __il::Gc<crate::System::IO::Stream>, level: i32) = ".ctor";
            inst fn _ctor_i32__cordl_bool4(output: __il::Gc<crate::System::IO::Stream>, level: i32, nowrap: bool) = ".ctor";
            inst fn get_CanRead() -> bool;
            inst fn get_CanSeek() -> bool;
            inst fn get_CanWrite() -> bool;
            virtual(44) fn get_FlushMode() -> i32;
            inst fn get_Length() -> i64;
            inst fn get_Position() -> i64;
            virtual(46) fn get_TotalIn() -> i64;
            virtual(47) fn get_TotalOut() -> i64;
            virtual(45) fn set_FlushMode(value: i32);
            inst fn set_Position(value: i64);
        }
    }
}
