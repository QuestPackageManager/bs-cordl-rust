use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Prng+Drbg+HMacSP800Drbg")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Prng.Drbg", "HMacSP800Drbg", feature = "Org+BouncyCastle+Crypto+Prng+Drbg+HMacSP800Drbg")]
    class HMacSP800Drbg: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Prng::Drbg::ISP80090Drbg,
        }
        fields {
            pub mK: __il::Gc<__il::Il2CppArray<u8>>,
            pub mV: __il::Gc<__il::Il2CppArray<u8>>,
            pub mEntropySource: __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySource>,
            pub mHMac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>,
            pub mSecurityStrength: i32,
            pub mReseedCounter: i64,
        }
        methods {
            inst fn Generate(output: __il::Gc<__il::Il2CppArray<u8>>, additionalInput: __il::Gc<__il::Il2CppArray<u8>>, predictionResistant: bool) -> i32;
            inst fn GetEntropy() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(hMac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>, securityStrength: i32, entropySource: __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySource>, personalizationString: __il::Gc<__il::Il2CppArray<u8>>, nonce: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn Reseed(additionalInput: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(hMac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>, securityStrength: i32, entropySource: __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySource>, personalizationString: __il::Gc<__il::Il2CppArray<u8>>, nonce: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_BlockSize() -> i32;
            inst fn hmac_DRBG_Update(seedMaterial: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn hmac_DRBG_Update_Func(seedMaterial: __il::Gc<__il::Il2CppArray<u8>>, vValue: u8);
        }
    }
}
