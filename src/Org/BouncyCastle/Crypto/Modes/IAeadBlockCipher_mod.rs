use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Modes+IAeadBlockCipher")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Modes", "IAeadBlockCipher", feature = "Org+BouncyCastle+Crypto+Modes+IAeadBlockCipher")]
    interface IAeadBlockCipher, contract = IAeadBlockCipher_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::Modes::IAeadCipher,
        }
        methods {
            virtual(0) fn GetBlockSize() -> i32;
            virtual(1) fn GetUnderlyingCipher() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>;
        }
    }
}
