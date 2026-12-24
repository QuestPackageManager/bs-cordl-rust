use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+BulkCipherAlgorithm")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "BulkCipherAlgorithm", feature = "Org+BouncyCastle+Crypto+Tls+BulkCipherAlgorithm")]
    class BulkCipherAlgorithm: __il::Il2CppObject, contract = BulkCipherAlgorithm_Methods {
        consts {
            aes: i32 = 6i32;
            cls_3des: i32 = 4i32;
            cls_null: i32 = 0i32;
            des: i32 = 3i32;
            des40: i32 = 5i32;
            idea: i32 = 7i32;
            rc2: i32 = 2i32;
            rc4: i32 = 1i32;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
