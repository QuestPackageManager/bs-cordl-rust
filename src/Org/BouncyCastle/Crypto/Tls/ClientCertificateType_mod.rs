use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+ClientCertificateType")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "ClientCertificateType", feature = "Org+BouncyCastle+Crypto+Tls+ClientCertificateType")]
    class ClientCertificateType: __il::Il2CppObject, contract = ClientCertificateType_Methods {
        consts {
            dss_ephemeral_dh_RESERVED: u8 = 6u8;
            dss_fixed_dh: u8 = 4u8;
            dss_sign: u8 = 2u8;
            ecdsa_fixed_ecdh: u8 = 66u8;
            ecdsa_sign: u8 = 64u8;
            fortezza_dms_RESERVED: u8 = 20u8;
            rsa_ephemeral_dh_RESERVED: u8 = 5u8;
            rsa_fixed_dh: u8 = 3u8;
            rsa_fixed_ecdh: u8 = 65u8;
            rsa_sign: u8 = 1u8;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
