use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IO+CipherStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.IO", "CipherStream", feature = "Org+BouncyCastle+Crypto+IO+CipherStream")]
    class CipherStream: crate::System::IO::Stream {
        fields {
            pub stream: __il::Gc<crate::System::IO::Stream>,
            pub inCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBufferedCipher>,
            pub outCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBufferedCipher>,
            pub mInBuf: __il::Gc<__il::Il2CppArray<u8>>,
            pub mInPos: i32,
            pub inStreamEnded: bool,
        }
        methods {
            virtual(21) fn Close();
            inst fn FillInBuf() -> bool;
            virtual(23) fn Flush();
            ctor fn New(stream: __il::Gc<crate::System::IO::Stream>, readCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBufferedCipher>, writeCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBufferedCipher>);
            virtual(35) fn Read(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32;
            inst fn ReadAndProcessBlock() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(37) fn ReadByte() -> i32;
            inst fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            inst fn SetLength(length: i64);
            virtual(38) fn Write(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            virtual(40) fn WriteByte(b: u8);
            inst fn _ctor(stream: __il::Gc<crate::System::IO::Stream>, readCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBufferedCipher>, writeCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBufferedCipher>) = ".ctor";
            virtual(8) fn get_CanRead() -> bool;
            virtual(9) fn get_CanSeek() -> bool;
            virtual(11) fn get_CanWrite() -> bool;
            inst fn get_Length() -> i64;
            inst fn get_Position() -> i64;
            inst fn get_ReadCipher() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBufferedCipher>;
            inst fn get_WriteCipher() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBufferedCipher>;
            inst fn set_Position(value: i64);
        }
    }
}
