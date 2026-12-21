use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DefaultTlsCipherFactory")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DefaultTlsCipherFactory", feature = "Org+BouncyCastle+Crypto+Tls+DefaultTlsCipherFactory")]
    class DefaultTlsCipherFactory: crate::Org::BouncyCastle::Crypto::Tls::AbstractTlsCipherFactory {
        methods {
            virtual(6) fn CreateAESCipher(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, cipherKeySize: i32, macAlgorithm: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsBlockCipher>;
            virtual(20) fn CreateAeadBlockCipher_Aes_Ccm() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Modes::IAeadBlockCipher>;
            virtual(21) fn CreateAeadBlockCipher_Aes_Gcm() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Modes::IAeadBlockCipher>;
            virtual(22) fn CreateAeadBlockCipher_Aes_Ocb() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Modes::IAeadBlockCipher>;
            virtual(23) fn CreateAeadBlockCipher_Camellia_Gcm() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Modes::IAeadBlockCipher>;
            virtual(19) fn CreateAesBlockCipher() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>;
            virtual(17) fn CreateAesEngine() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>;
            virtual(24) fn CreateCamelliaBlockCipher() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>;
            virtual(7) fn CreateCamelliaCipher(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, cipherKeySize: i32, macAlgorithm: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsBlockCipher>;
            virtual(18) fn CreateCamelliaEngine() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>;
            virtual(8) fn CreateChaCha20Poly1305(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipher>;
            virtual(5) fn CreateCipher(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, encryptionAlgorithm: i32, macAlgorithm: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsCipher>;
            virtual(9) fn CreateCipher_Aes_Ccm(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, cipherKeySize: i32, macSize: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsAeadCipher>;
            virtual(10) fn CreateCipher_Aes_Gcm(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, cipherKeySize: i32, macSize: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsAeadCipher>;
            virtual(11) fn CreateCipher_Aes_Ocb(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, cipherKeySize: i32, macSize: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsAeadCipher>;
            virtual(12) fn CreateCipher_Camellia_Gcm(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, cipherKeySize: i32, macSize: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsAeadCipher>;
            virtual(25) fn CreateDesEdeBlockCipher() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>;
            virtual(13) fn CreateDesEdeCipher(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, macAlgorithm: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsBlockCipher>;
            virtual(28) fn CreateHMacDigest(macAlgorithm: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>;
            virtual(14) fn CreateNullCipher(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, macAlgorithm: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsNullCipher>;
            virtual(15) fn CreateRC4Cipher(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, cipherKeySize: i32, macAlgorithm: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsStreamCipher>;
            virtual(26) fn CreateRC4StreamCipher() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IStreamCipher>;
            virtual(27) fn CreateSeedBlockCipher() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>;
            virtual(16) fn CreateSeedCipher(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, macAlgorithm: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsBlockCipher>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
