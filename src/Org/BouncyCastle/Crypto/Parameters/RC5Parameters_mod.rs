use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+RC5Parameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "RC5Parameters", feature = "Org+BouncyCastle+Crypto+Parameters+RC5Parameters")]
    class RC5Parameters: crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter {
        fields {
            pub rounds: i32,
        }
        methods {
            ctor fn New(key: __il::Gc<__il::Il2CppArray<u8>>, rounds: i32);
            inst fn _ctor(key: __il::Gc<__il::Il2CppArray<u8>>, rounds: i32) = ".ctor";
            inst fn get_Rounds() -> i32;
        }
    }
}
