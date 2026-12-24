use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Encoders+Base64Encoder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Encoders", "Base64Encoder", feature = "Org+BouncyCastle+Utilities+Encoders+Base64Encoder")]
    class Base64Encoder: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Utilities::Encoders::IEncoder,
        }
        fields {
            pub encodingTable: __il::Gc<__il::Il2CppArray<u8>>,
            pub padding: u8,
            pub decodingTable: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn Decode(data: __il::Gc<__il::Il2CppArray<u8>>, off: i32, length: i32, outStream: __il::Gc<crate::System::IO::Stream>) -> i32;
            inst fn DecodeString(data: __il::Gc<__il::Il2CppString>, outStream: __il::Gc<crate::System::IO::Stream>) -> i32;
            inst fn Encode_Il2CppArray_i32_0(inBuf: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32, outBuf: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32 = "Encode";
            inst fn Encode_Stream1(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32, outStream: __il::Gc<crate::System::IO::Stream>) -> i32 = "Encode";
            inst fn InitialiseDecodingTable();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn decodeLastBlock(outStream: __il::Gc<crate::System::IO::Stream>, c1: __il::Il2CppChar, c2: __il::Il2CppChar, c3: __il::Il2CppChar, c4: __il::Il2CppChar) -> i32;
            inst fn ignore(c: __il::Il2CppChar) -> bool;
            inst fn nextI_Il2CppArray0(data: __il::Gc<__il::Il2CppArray<u8>>, i: i32, finish: i32) -> i32 = "nextI";
            inst fn nextI_Il2CppString1(data: __il::Gc<__il::Il2CppString>, i: i32, finish: i32) -> i32 = "nextI";
        }
    }
}
