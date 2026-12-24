use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+PrfAlgorithm")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "PrfAlgorithm", feature = "Org+BouncyCastle+Crypto+Tls+PrfAlgorithm")]
    class PrfAlgorithm: __il::Il2CppObject, contract = PrfAlgorithm_Methods {
        consts {
            tls_prf_legacy: i32 = 0i32;
            tls_prf_sha256: i32 = 1i32;
            tls_prf_sha384: i32 = 2i32;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
