use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+SrtpProtectionProfile")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "SrtpProtectionProfile", feature = "Org+BouncyCastle+Crypto+Tls+SrtpProtectionProfile")]
    class SrtpProtectionProfile: __il::Il2CppObject, contract = SrtpProtectionProfile_Methods {
        consts {
            SRTP_AEAD_AES_128_GCM: i32 = 7i32;
            SRTP_AEAD_AES_256_GCM: i32 = 8i32;
            SRTP_AES128_CM_HMAC_SHA1_32: i32 = 2i32;
            SRTP_AES128_CM_HMAC_SHA1_80: i32 = 1i32;
            SRTP_NULL_HMAC_SHA1_32: i32 = 6i32;
            SRTP_NULL_HMAC_SHA1_80: i32 = 5i32;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
