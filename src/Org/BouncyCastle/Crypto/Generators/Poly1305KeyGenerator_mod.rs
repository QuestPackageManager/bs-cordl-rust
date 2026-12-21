use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Generators+Poly1305KeyGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Generators", "Poly1305KeyGenerator", feature = "Org+BouncyCastle+Crypto+Generators+Poly1305KeyGenerator")]
    class Poly1305KeyGenerator: crate::Org::BouncyCastle::Crypto::CipherKeyGenerator {
        consts {
            R_MASK_HIGH_4: u8 = 15u8;
            R_MASK_LOW_2: u8 = 252u8;
        }
        methods {
            static fn CheckKey(key: __il::Gc<__il::Il2CppArray<u8>>);
            static fn CheckMask(b: u8, mask: u8);
            static fn Clamp(key: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(5) fn engineGenerateKey() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(4) fn engineInit(param: __il::Gc<crate::Org::BouncyCastle::Crypto::KeyGenerationParameters>);
        }
    }
}
