use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+EncryptionAlgorithm")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "EncryptionAlgorithm", feature = "Org+BouncyCastle+Crypto+Tls+EncryptionAlgorithm")]
    class EncryptionAlgorithm: __il::Il2CppObject, contract = EncryptionAlgorithm_Methods {
        consts {
            AES_128_CBC: i32 = 8i32;
            AES_128_CCM: i32 = 15i32;
            AES_128_CCM_8: i32 = 16i32;
            AES_128_GCM: i32 = 10i32;
            AES_128_OCB_TAGLEN96: i32 = 103i32;
            AES_256_CBC: i32 = 9i32;
            AES_256_CCM: i32 = 17i32;
            AES_256_CCM_8: i32 = 18i32;
            AES_256_GCM: i32 = 11i32;
            AES_256_OCB_TAGLEN96: i32 = 104i32;
            CAMELLIA_128_CBC: i32 = 12i32;
            CAMELLIA_128_GCM: i32 = 19i32;
            CAMELLIA_256_CBC: i32 = 13i32;
            CAMELLIA_256_GCM: i32 = 20i32;
            CHACHA20_POLY1305: i32 = 21i32;
            DES40_CBC: i32 = 5i32;
            DES_CBC: i32 = 6i32;
            IDEA_CBC: i32 = 4i32;
            RC2_CBC_40: i32 = 3i32;
            RC4_128: i32 = 2i32;
            RC4_40: i32 = 1i32;
            SEED_CBC: i32 = 14i32;
            _cordl_NULL: i32 = 0i32;
            cls_3DES_EDE_CBC: i32 = 7i32;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
