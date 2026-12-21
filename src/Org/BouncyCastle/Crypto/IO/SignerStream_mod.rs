use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IO+SignerStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.IO", "SignerStream", feature = "Org+BouncyCastle+Crypto+IO+SignerStream")]
    class SignerStream: crate::System::IO::Stream {
        fields {
            pub stream: __il::Gc<crate::System::IO::Stream>,
            pub inSigner: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>,
            pub outSigner: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>,
        }
        methods {
            virtual(21) fn Close();
            virtual(23) fn Flush();
            ctor fn New(stream: __il::Gc<crate::System::IO::Stream>, readSigner: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>, writeSigner: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>);
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            virtual(37) fn ReadByte() -> i32;
            virtual(42) fn ReadSigner() -> __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>;
            virtual(33) fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            virtual(34) fn SetLength(length: i64);
            virtual(38) fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            virtual(40) fn WriteByte(b: u8);
            virtual(43) fn WriteSigner() -> __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>;
            inst fn _ctor(stream: __il::Gc<crate::System::IO::Stream>, readSigner: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>, writeSigner: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>) = ".ctor";
            virtual(8) fn get_CanRead() -> bool;
            virtual(9) fn get_CanSeek() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            virtual(12) fn get_Length() -> i64;
            virtual(13) fn get_Position() -> i64;
            virtual(14) fn set_Position(value: i64);
        }
    }
}
