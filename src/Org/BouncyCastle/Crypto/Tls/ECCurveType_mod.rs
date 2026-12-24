use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+ECCurveType")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "ECCurveType", feature = "Org+BouncyCastle+Crypto+Tls+ECCurveType")]
    class ECCurveType: __il::Il2CppObject, contract = ECCurveType_Methods {
        consts {
            explicit_char2: u8 = 2u8;
            explicit_prime: u8 = 1u8;
            named_curve: u8 = 3u8;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
