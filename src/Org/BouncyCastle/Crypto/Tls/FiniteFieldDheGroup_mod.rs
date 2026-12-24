use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+FiniteFieldDheGroup")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "FiniteFieldDheGroup", feature = "Org+BouncyCastle+Crypto+Tls+FiniteFieldDheGroup")]
    class FiniteFieldDheGroup: __il::Il2CppObject, contract = FiniteFieldDheGroup_Methods {
        consts {
            ffdhe2432: u8 = 0u8;
            ffdhe3072: u8 = 1u8;
            ffdhe4096: u8 = 2u8;
            ffdhe6144: u8 = 3u8;
            ffdhe8192: u8 = 4u8;
        }
        methods {
            static fn IsValid(group: u8) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
