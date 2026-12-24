use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+SupplementalDataType")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "SupplementalDataType", feature = "Org+BouncyCastle+Crypto+Tls+SupplementalDataType")]
    class SupplementalDataType: __il::Il2CppObject, contract = SupplementalDataType_Methods {
        consts {
            user_mapping_data: i32 = 0i32;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
