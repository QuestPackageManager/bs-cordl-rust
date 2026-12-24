use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+MaxFragmentLength")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "MaxFragmentLength", feature = "Org+BouncyCastle+Crypto+Tls+MaxFragmentLength")]
    class MaxFragmentLength: __il::Il2CppObject, contract = MaxFragmentLength_Methods {
        consts {
            pow2_10: u8 = 2u8;
            pow2_11: u8 = 3u8;
            pow2_12: u8 = 4u8;
            pow2_9: u8 = 1u8;
        }
        methods {
            static fn IsValid(maxFragmentLength: u8) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
