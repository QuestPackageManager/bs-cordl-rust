use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+MacAlgorithm")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "MacAlgorithm", feature = "Org+BouncyCastle+Crypto+Tls+MacAlgorithm")]
    class MacAlgorithm: __il::Il2CppObject, contract = MacAlgorithm_Methods {
        consts {
            cls_null: i32 = 0i32;
            hmac_md5: i32 = 1i32;
            hmac_sha1: i32 = 2i32;
            hmac_sha256: i32 = 3i32;
            hmac_sha384: i32 = 4i32;
            hmac_sha512: i32 = 5i32;
            md5: i32 = 1i32;
            sha: i32 = 2i32;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
