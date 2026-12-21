use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Operators+BufferedCipherWrapper")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Operators", "BufferedCipherWrapper", feature = "Org+BouncyCastle+Crypto+Operators+BufferedCipherWrapper")]
    class BufferedCipherWrapper: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ICipher,
        }
        fields {
            pub bufferedCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBufferedCipher>,
            pub stream: __il::Gc<crate::Org::BouncyCastle::Crypto::IO::CipherStream>,
        }
        methods {
            inst fn GetMaxOutputSize(inputLen: i32) -> i32;
            inst fn GetUpdateOutputSize(inputLen: i32) -> i32;
            ctor fn New(bufferedCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBufferedCipher>, source: __il::Gc<crate::System::IO::Stream>);
            inst fn _ctor(bufferedCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBufferedCipher>, source: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn get_Stream() -> __il::Gc<crate::System::IO::Stream>;
        }
    }
}
