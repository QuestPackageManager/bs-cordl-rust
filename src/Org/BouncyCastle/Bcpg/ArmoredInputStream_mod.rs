use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+ArmoredInputStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "ArmoredInputStream", feature = "Org+BouncyCastle+Bcpg+ArmoredInputStream")]
    class ArmoredInputStream: crate::Org::BouncyCastle::Utilities::IO::BaseInputStream {
        fields {
            pub input: __il::Gc<crate::System::IO::Stream>,
            pub start: bool,
            pub outBuf: __il::Gc<__il::Il2CppArray<i32>>,
            pub bufPtr: i32,
            pub crc: __il::Gc<crate::Org::BouncyCastle::Bcpg::Crc24>,
            pub crcFound: bool,
            pub hasHeaders: bool,
            pub header: __il::Gc<__il::Il2CppString>,
            pub newLineFound: bool,
            pub clearText: bool,
            pub restart: bool,
            pub headerList: __il::Gc<crate::System::Collections::IList>,
            pub lastC: i32,
            pub isEndOfStream: bool,
        }
        methods {
            virtual(21) fn Close();
            inst fn Decode(in0: i32, in1: i32, in2: i32, in3: i32, result: __il::Gc<__il::Il2CppArray<i32>>) -> i32;
            inst fn DoReadByte() -> i32;
            inst fn GetArmorHeaderLine() -> __il::Gc<__il::Il2CppString>;
            inst fn GetArmorHeaders() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn IsClearText() -> bool;
            inst fn IsEndOfStream() -> bool;
            ctor fn New_Stream0(input: __il::Gc<crate::System::IO::Stream>);
            ctor fn New__cordl_bool1(input: __il::Gc<crate::System::IO::Stream>, hasHeaders: bool);
            inst fn ParseHeaders() -> bool;
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            virtual(37) fn ReadByte() -> i32;
            inst fn ReadByteClearText() -> i32;
            inst fn ReadClearText(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            inst fn ReadIgnoreSpace() -> i32;
            inst fn ReadIgnoreWhitespace() -> i32;
            inst fn _ctor_Stream0(input: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn _ctor__cordl_bool1(input: __il::Gc<crate::System::IO::Stream>, hasHeaders: bool) = ".ctor";
        }
    }
}
