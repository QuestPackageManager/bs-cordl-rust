use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+IndefiniteLengthInputStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "IndefiniteLengthInputStream", feature = "Org+BouncyCastle+Asn1+IndefiniteLengthInputStream")]
    class IndefiniteLengthInputStream: crate::Org::BouncyCastle::Asn1::LimitedInputStream, fields_at = 0x3c {
        fields {
            pub _lookAhead: i32,
            pub _eofOn00: bool,
        }
        methods {
            inst fn CheckForEof() -> bool;
            ctor fn New(inStream: __il::Gc<crate::System::IO::Stream>, limit: i32);
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            virtual(37) fn ReadByte() -> i32;
            inst fn RequireByte() -> i32;
            inst fn SetEofOn00(eofOn00: bool);
            inst fn _ctor(inStream: __il::Gc<crate::System::IO::Stream>, limit: i32) = ".ctor";
        }
    }
}
