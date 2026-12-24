use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+ContentType")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "ContentType", feature = "Org+BouncyCastle+Crypto+Tls+ContentType")]
    class ContentType: __il::Il2CppObject, contract = ContentType_Methods {
        consts {
            alert: u8 = 21u8;
            application_data: u8 = 23u8;
            change_cipher_spec: u8 = 20u8;
            handshake: u8 = 22u8;
            heartbeat: u8 = 24u8;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
