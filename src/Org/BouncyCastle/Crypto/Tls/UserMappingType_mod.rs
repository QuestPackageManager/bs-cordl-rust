use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+UserMappingType")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "UserMappingType", feature = "Org+BouncyCastle+Crypto+Tls+UserMappingType")]
    class UserMappingType: __il::Il2CppObject, contract = UserMappingType_Methods {
        consts {
            upn_domain_hint: u8 = 64u8;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
