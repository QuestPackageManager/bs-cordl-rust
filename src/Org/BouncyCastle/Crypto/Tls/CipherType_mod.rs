use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+CipherType")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "CipherType", feature = "Org+BouncyCastle+Crypto+Tls+CipherType")]
    class CipherType: __il::Il2CppObject, contract = CipherType_Methods {
        consts {
            aead: i32 = 2i32;
            block: i32 = 1i32;
            stream: i32 = 0i32;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
