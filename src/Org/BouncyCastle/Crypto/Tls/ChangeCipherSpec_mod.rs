use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+ChangeCipherSpec")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "ChangeCipherSpec", feature = "Org+BouncyCastle+Crypto+Tls+ChangeCipherSpec")]
    class ChangeCipherSpec: __il::Il2CppObject, contract = ChangeCipherSpec_Methods {
        consts {
            change_cipher_spec: u8 = 1u8;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
