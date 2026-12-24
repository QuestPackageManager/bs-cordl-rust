use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+KeyExchangeAlgorithm")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "KeyExchangeAlgorithm", feature = "Org+BouncyCastle+Crypto+Tls+KeyExchangeAlgorithm")]
    class KeyExchangeAlgorithm: __il::Il2CppObject, contract = KeyExchangeAlgorithm_Methods {
        consts {
            DHE_DSS: i32 = 3i32;
            DHE_DSS_EXPORT: i32 = 4i32;
            DHE_PSK: i32 = 14i32;
            DHE_RSA: i32 = 5i32;
            DHE_RSA_EXPORT: i32 = 6i32;
            DH_DSS: i32 = 7i32;
            DH_DSS_EXPORT: i32 = 8i32;
            DH_RSA: i32 = 9i32;
            DH_RSA_EXPORT: i32 = 10i32;
            DH_anon: i32 = 11i32;
            DH_anon_EXPORT: i32 = 12i32;
            ECDHE_ECDSA: i32 = 17i32;
            ECDHE_PSK: i32 = 24i32;
            ECDHE_RSA: i32 = 19i32;
            ECDH_ECDSA: i32 = 16i32;
            ECDH_RSA: i32 = 18i32;
            ECDH_anon: i32 = 20i32;
            PSK: i32 = 13i32;
            RSA: i32 = 1i32;
            RSA_EXPORT: i32 = 2i32;
            RSA_PSK: i32 = 15i32;
            SRP: i32 = 21i32;
            SRP_DSS: i32 = 22i32;
            SRP_RSA: i32 = 23i32;
            _cordl_NULL: i32 = 0i32;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
