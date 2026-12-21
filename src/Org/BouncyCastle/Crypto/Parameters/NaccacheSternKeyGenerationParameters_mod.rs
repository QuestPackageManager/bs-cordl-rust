use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+NaccacheSternKeyGenerationParameters"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "NaccacheSternKeyGenerationParameters", feature = "Org+BouncyCastle+Crypto+Parameters+NaccacheSternKeyGenerationParameters")]
    class NaccacheSternKeyGenerationParameters: crate::Org::BouncyCastle::Crypto::KeyGenerationParameters, fields_at = 0x1c {
        fields {
            pub certainty: i32,
            pub countSmallPrimes: i32,
        }
        methods {
            ctor fn New_SecureRandom_i32_i32_i32_0(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, strength: i32, certainty: i32, countSmallPrimes: i32);
            ctor fn New__cordl_bool1(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, strength: i32, certainty: i32, countSmallPrimes: i32, debug: bool);
            inst fn _ctor_SecureRandom_i32_i32_i32_0(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, strength: i32, certainty: i32, countSmallPrimes: i32) = ".ctor";
            inst fn _ctor__cordl_bool1(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, strength: i32, certainty: i32, countSmallPrimes: i32, debug: bool) = ".ctor";
            inst fn get_Certainty() -> i32;
            inst fn get_CountSmallPrimes() -> i32;
            inst fn get_IsDebug() -> bool;
        }
    }
}
