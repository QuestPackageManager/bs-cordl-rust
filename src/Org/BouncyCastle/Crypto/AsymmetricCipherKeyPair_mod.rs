use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+AsymmetricCipherKeyPair")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "AsymmetricCipherKeyPair", feature = "Org+BouncyCastle+Crypto+AsymmetricCipherKeyPair")]
    class AsymmetricCipherKeyPair: __il::Il2CppObject {
        fields {
            pub publicParameter: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>,
            pub privateParameter: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>,
        }
        methods {
            ctor fn New(publicParameter: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, privateParameter: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>);
            inst fn _ctor(publicParameter: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, privateParameter: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) = ".ctor";
            inst fn get_Private() -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>;
            inst fn get_Public() -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>;
        }
    }
}
