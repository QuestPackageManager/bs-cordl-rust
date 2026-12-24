use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+ClientAuthenticationType")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "ClientAuthenticationType", feature = "Org+BouncyCastle+Crypto+Tls+ClientAuthenticationType")]
    class ClientAuthenticationType: __il::Il2CppObject, contract = ClientAuthenticationType_Methods {
        consts {
            anonymous: u8 = 0u8;
            certificate_based: u8 = 1u8;
            psk: u8 = 2u8;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
