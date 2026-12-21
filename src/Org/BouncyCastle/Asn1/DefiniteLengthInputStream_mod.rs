use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+DefiniteLengthInputStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "DefiniteLengthInputStream", feature = "Org+BouncyCastle+Asn1+DefiniteLengthInputStream")]
    class DefiniteLengthInputStream: crate::Org::BouncyCastle::Asn1::LimitedInputStream, fields_at = 0x3c {
        fields {
            pub _originalLength: i32,
            pub _remaining: i32,
        }
        methods {
            ctor fn New(inStream: __il::Gc<crate::System::IO::Stream>, length: i32, limit: i32);
            virtual(35) fn Read(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32) -> i32;
            inst fn ReadAllIntoByteArray(buf: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(37) fn ReadByte() -> i32;
            inst fn ToArray() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor(inStream: __il::Gc<crate::System::IO::Stream>, length: i32, limit: i32) = ".ctor";
            inst fn get_Remaining() -> i32;
        }
    }
}
