use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpEncryptedData")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpEncryptedData", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpEncryptedData")]
    class PgpEncryptedData: __il::Il2CppObject, contract = PgpEncryptedData_Methods {
        fields {
            pub encData: __il::Gc<crate::Org::BouncyCastle::Bcpg::InputStreamPacket>,
            pub encStream: __il::Gc<crate::System::IO::Stream>,
            pub truncStream: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpEncryptedData_TruncatedStream>,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpEncryptedData+TruncatedStream")]
            pub TruncatedStream = crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpEncryptedData_TruncatedStream;
        }
        methods {
            virtual(4) fn GetInputStream() -> __il::Gc<crate::System::IO::Stream>;
            inst fn IsIntegrityProtected() -> bool;
            ctor fn New(encData: __il::Gc<crate::Org::BouncyCastle::Bcpg::InputStreamPacket>);
            inst fn Verify() -> bool;
            inst fn _ctor(encData: __il::Gc<crate::Org::BouncyCastle::Bcpg::InputStreamPacket>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpEncryptedData+TruncatedStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpEncryptedData/TruncatedStream", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpEncryptedData+TruncatedStream")]
    class PgpEncryptedData_TruncatedStream: crate::Org::BouncyCastle::Utilities::IO::BaseInputStream {
        fields {
            pub inStr: __il::Gc<crate::System::IO::Stream>,
            pub lookAhead: __il::Gc<__il::Il2CppArray<u8>>,
            pub bufStart: i32,
            pub bufEnd: i32,
        }
        consts {
            LookAheadBufLimit: i32 = 490i32;
            LookAheadBufSize: i32 = 512i32;
            LookAheadSize: i32 = 22i32;
        }
        methods {
            inst fn FillBuffer() -> i32;
            inst fn GetLookAhead() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(inStr: __il::Gc<crate::System::IO::Stream>);
            virtual(35) fn Read(buf: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32) -> i32;
            virtual(37) fn ReadByte() -> i32;
            inst fn _ctor(inStr: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
