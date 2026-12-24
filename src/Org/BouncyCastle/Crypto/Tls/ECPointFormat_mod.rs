use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+ECPointFormat")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "ECPointFormat", feature = "Org+BouncyCastle+Crypto+Tls+ECPointFormat")]
    class ECPointFormat: __il::Il2CppObject, contract = ECPointFormat_Methods {
        consts {
            ansiX962_compressed_char2: u8 = 2u8;
            ansiX962_compressed_prime: u8 = 1u8;
            uncompressed: u8 = 0u8;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
