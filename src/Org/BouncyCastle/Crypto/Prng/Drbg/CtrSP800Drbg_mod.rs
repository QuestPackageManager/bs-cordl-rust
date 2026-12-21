use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Prng+Drbg+CtrSP800Drbg")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Prng.Drbg", "CtrSP800Drbg", feature = "Org+BouncyCastle+Crypto+Prng+Drbg+CtrSP800Drbg")]
    class CtrSP800Drbg: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Prng::Drbg::ISP80090Drbg,
        }
        fields {
            pub mEntropySource: __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySource>,
            pub mEngine: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>,
            pub mKeySizeInBits: i32,
            pub mSeedLength: i32,
            pub mSecurityStrength: i32,
            pub mKey: __il::Gc<__il::Il2CppArray<u8>>,
            pub mV: __il::Gc<__il::Il2CppArray<u8>>,
            pub mReseedCounter: i64,
            pub mIsTdea: bool,
        }
        methods {
            inst fn AddOneTo(longer: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn BCC(bccOut: __il::Gc<__il::Il2CppArray<u8>>, k: __il::Gc<__il::Il2CppArray<u8>>, iV: __il::Gc<__il::Il2CppArray<u8>>, data: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn Block_Cipher_df(inputString: __il::Gc<__il::Il2CppArray<u8>>, bitLength: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn CTR_DRBG_Instantiate_algorithm(entropy: __il::Gc<__il::Il2CppArray<u8>>, nonce: __il::Gc<__il::Il2CppArray<u8>>, personalisationString: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn CTR_DRBG_Reseed_algorithm(additionalInput: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn CTR_DRBG_Update(seed: __il::Gc<__il::Il2CppArray<u8>>, key: __il::Gc<__il::Il2CppArray<u8>>, v: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn ExpandKey(key: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn Generate(output: __il::Gc<__il::Il2CppArray<u8>>, additionalInput: __il::Gc<__il::Il2CppArray<u8>>, predictionResistant: bool) -> i32;
            inst fn GetEntropy() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetMaxSecurityStrength(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, keySizeInBits: i32) -> i32;
            inst fn IsTdea(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>) -> bool;
            ctor fn New(engine: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, keySizeInBits: i32, securityStrength: i32, entropySource: __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySource>, personalizationString: __il::Gc<__il::Il2CppArray<u8>>, nonce: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn PadKey(keyMaster: __il::Gc<__il::Il2CppArray<u8>>, keyOff: i32, tmp: __il::Gc<__il::Il2CppArray<u8>>, tmpOff: i32);
            inst fn Reseed(additionalInput: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn XOR(output: __il::Gc<__il::Il2CppArray<u8>>, a: __il::Gc<__il::Il2CppArray<u8>>, b: __il::Gc<__il::Il2CppArray<u8>>, bOff: i32);
            inst fn _ctor(engine: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, keySizeInBits: i32, securityStrength: i32, entropySource: __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySource>, personalizationString: __il::Gc<__il::Il2CppArray<u8>>, nonce: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn copyIntToByteArray(buf: __il::Gc<__il::Il2CppArray<u8>>, value: i32, offSet: i32);
            inst fn get_BlockSize() -> i32;
        }
    }
}
