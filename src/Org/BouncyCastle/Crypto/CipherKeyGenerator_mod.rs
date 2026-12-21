use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+CipherKeyGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto", "CipherKeyGenerator", feature = "Org+BouncyCastle+Crypto+CipherKeyGenerator")]
    class CipherKeyGenerator: __il::Il2CppObject {
        fields {
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
            pub strength: i32,
            pub uninitialised: bool,
            pub defaultStrength: i32,
        }
        methods {
            inst fn GenerateKey() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::KeyGenerationParameters>);
            ctor fn New_0();
            ctor fn New_i32_1(defaultStrength: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(defaultStrength: i32) = ".ctor";
            virtual(5) fn engineGenerateKey() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(4) fn engineInit(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::KeyGenerationParameters>);
            inst fn get_DefaultStrength() -> i32;
        }
    }
}
