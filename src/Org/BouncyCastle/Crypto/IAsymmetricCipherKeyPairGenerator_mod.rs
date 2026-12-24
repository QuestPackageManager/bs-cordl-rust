use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+IAsymmetricCipherKeyPairGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "IAsymmetricCipherKeyPairGenerator", feature = "Org+BouncyCastle+Crypto+IAsymmetricCipherKeyPairGenerator")]
    interface IAsymmetricCipherKeyPairGenerator, contract = IAsymmetricCipherKeyPairGenerator_Methods {
        methods {
            virtual(1) fn GenerateKeyPair() -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricCipherKeyPair>;
            virtual(0) fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::KeyGenerationParameters>);
        }
    }
}
