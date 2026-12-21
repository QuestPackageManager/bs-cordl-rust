use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Prng+X931Rng")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Prng", "X931Rng", feature = "Org+BouncyCastle+Crypto+Prng+X931Rng")]
    class X931Rng: __il::Il2CppObject {
        fields {
            pub mEngine: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>,
            pub mEntropySource: __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySource>,
            pub mDT: __il::Gc<__il::Il2CppArray<u8>>,
            pub mI: __il::Gc<__il::Il2CppArray<u8>>,
            pub mR: __il::Gc<__il::Il2CppArray<u8>>,
            pub mV: __il::Gc<__il::Il2CppArray<u8>>,
            pub mReseedCounter: i64,
        }
        consts {
            BLOCK128_MAX_BITS_REQUEST: i32 = 262144i32;
            BLOCK128_RESEED_MAX: i64 = 8388608i64;
            BLOCK64_MAX_BITS_REQUEST: i32 = 4096i32;
            BLOCK64_RESEED_MAX: i64 = 32768i64;
        }
        methods {
            inst fn Generate(output: __il::Gc<__il::Il2CppArray<u8>>, predictionResistant: bool) -> i32;
            inst fn Increment(val: __il::Gc<__il::Il2CppArray<u8>>);
            static fn IsTooLarge(bytes: __il::Gc<__il::Il2CppArray<u8>>, maxBytes: i32) -> bool;
            ctor fn New(engine: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, dateTimeVector: __il::Gc<__il::Il2CppArray<u8>>, entropySource: __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySource>);
            inst fn Process(res: __il::Gc<__il::Il2CppArray<u8>>, a: __il::Gc<__il::Il2CppArray<u8>>, b: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn Reseed();
            inst fn _ctor(engine: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, dateTimeVector: __il::Gc<__il::Il2CppArray<u8>>, entropySource: __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySource>) = ".ctor";
            inst fn get_EntropySource() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySource>;
        }
    }
}
