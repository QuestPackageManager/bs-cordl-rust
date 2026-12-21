use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+KeyGenerationParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "KeyGenerationParameters", feature = "Org+BouncyCastle+Crypto+KeyGenerationParameters")]
    class KeyGenerationParameters: __il::Il2CppObject {
        fields {
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
            pub strength: i32,
        }
        methods {
            ctor fn New(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, strength: i32);
            inst fn _ctor(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, strength: i32) = ".ctor";
            inst fn get_Random() -> __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>;
            inst fn get_Strength() -> i32;
        }
    }
}
