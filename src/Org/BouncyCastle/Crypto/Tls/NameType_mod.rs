use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+NameType")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "NameType", feature = "Org+BouncyCastle+Crypto+Tls+NameType")]
    class NameType: __il::Il2CppObject, contract = NameType_Methods {
        consts {
            host_name: u8 = 0u8;
        }
        methods {
            static fn IsValid(nameType: u8) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
