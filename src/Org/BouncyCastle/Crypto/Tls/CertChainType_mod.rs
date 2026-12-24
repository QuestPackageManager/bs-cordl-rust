use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+CertChainType")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "CertChainType", feature = "Org+BouncyCastle+Crypto+Tls+CertChainType")]
    class CertChainType: __il::Il2CppObject, contract = CertChainType_Methods {
        consts {
            individual_certs: u8 = 0u8;
            pkipath: u8 = 1u8;
        }
        methods {
            static fn IsValid(certChainType: u8) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
