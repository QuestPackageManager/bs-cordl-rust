use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+SignatureAlgorithm")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "SignatureAlgorithm", feature = "Org+BouncyCastle+Crypto+Tls+SignatureAlgorithm")]
    class SignatureAlgorithm: __il::Il2CppObject, contract = SignatureAlgorithm_Methods {
        consts {
            anonymous: u8 = 0u8;
            dsa: u8 = 2u8;
            ecdsa: u8 = 3u8;
            rsa: u8 = 1u8;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
