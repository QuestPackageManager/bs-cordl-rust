use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Generators+DesEdeKeyGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Generators", "DesEdeKeyGenerator", feature = "Org+BouncyCastle+Crypto+Generators+DesEdeKeyGenerator")]
    class DesEdeKeyGenerator: crate::Org::BouncyCastle::Crypto::Generators::DesKeyGenerator {
        methods {
            ctor fn New_0();
            ctor fn New_i32_1(defaultStrength: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(defaultStrength: i32) = ".ctor";
            virtual(5) fn engineGenerateKey() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(4) fn engineInit(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::KeyGenerationParameters>);
        }
    }
}
