use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+IO+Streams")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.IO", "Streams", feature = "Org+BouncyCastle+Utilities+IO+Streams")]
    class Streams: __il::Il2CppObject {
        consts {
            BufferSize: i32 = 512i32;
        }
        methods {
            static fn Drain(inStr: __il::Gc<crate::System::IO::Stream>);
            ctor fn New();
            static fn PipeAll(inStr: __il::Gc<crate::System::IO::Stream>, outStr: __il::Gc<crate::System::IO::Stream>);
            static fn PipeAllLimited(inStr: __il::Gc<crate::System::IO::Stream>, limit: i64, outStr: __il::Gc<crate::System::IO::Stream>) -> i64;
            static fn ReadAll(inStr: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn ReadAllLimited(inStr: __il::Gc<crate::System::IO::Stream>, limit: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn ReadFully_Stream_Il2CppArray0(inStr: __il::Gc<crate::System::IO::Stream>, buf: __il::Gc<__il::Il2CppArray<u8>>) -> i32 = "ReadFully";
            static fn ReadFully_i32_i32_1(inStr: __il::Gc<crate::System::IO::Stream>, buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32) -> i32 = "ReadFully";
            static fn WriteBufTo_Il2CppArray_i32_1(buf: __il::Gc<crate::System::IO::MemoryStream>, output: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> i32 = "WriteBufTo";
            static fn WriteBufTo_Stream0(buf: __il::Gc<crate::System::IO::MemoryStream>, output: __il::Gc<crate::System::IO::Stream>) = "WriteBufTo";
            static fn WriteZeroes(outStr: __il::Gc<crate::System::IO::Stream>, count: i64);
            inst fn _ctor() = ".ctor";
        }
    }
}
