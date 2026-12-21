use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Prng+SP800SecureRandomBuilder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Prng", "SP800SecureRandomBuilder", feature = "Org+BouncyCastle+Crypto+Prng+SP800SecureRandomBuilder")]
    class SP800SecureRandomBuilder: __il::Il2CppObject {
        fields {
            pub mRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
            pub mEntropySourceProvider: __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySourceProvider>,
            pub mPersonalizationString: __il::Gc<__il::Il2CppArray<u8>>,
            pub mSecurityStrength: i32,
            pub mEntropyBitsRequired: i32,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Crypto+Prng+SP800SecureRandomBuilder+CtrDrbgProvider")]
            pub CtrDrbgProvider = crate::Org::BouncyCastle::Crypto::Prng::SP800SecureRandomBuilder_CtrDrbgProvider;
            #[cfg(feature = "Org+BouncyCastle+Crypto+Prng+SP800SecureRandomBuilder+HMacDrbgProvider")]
            pub HMacDrbgProvider = crate::Org::BouncyCastle::Crypto::Prng::SP800SecureRandomBuilder_HMacDrbgProvider;
            #[cfg(feature = "Org+BouncyCastle+Crypto+Prng+SP800SecureRandomBuilder+HashDrbgProvider")]
            pub HashDrbgProvider = crate::Org::BouncyCastle::Crypto::Prng::SP800SecureRandomBuilder_HashDrbgProvider;
        }
        methods {
            inst fn BuildCtr(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, keySizeInBits: i32, nonce: __il::Gc<__il::Il2CppArray<u8>>, predictionResistant: bool) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::SP800SecureRandom>;
            inst fn BuildHMac(hMac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>, nonce: __il::Gc<__il::Il2CppArray<u8>>, predictionResistant: bool) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::SP800SecureRandom>;
            inst fn BuildHash(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, nonce: __il::Gc<__il::Il2CppArray<u8>>, predictionResistant: bool) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::SP800SecureRandom>;
            ctor fn New_0();
            ctor fn New_IEntropySourceProvider2(entropySourceProvider: __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySourceProvider>);
            ctor fn New_SecureRandom__cordl_bool1(entropySource: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, predictionResistant: bool);
            inst fn SetEntropyBitsRequired(entropyBitsRequired: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::SP800SecureRandomBuilder>;
            inst fn SetPersonalizationString(personalizationString: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::SP800SecureRandomBuilder>;
            inst fn SetSecurityStrength(securityStrength: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::SP800SecureRandomBuilder>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IEntropySourceProvider2(entropySourceProvider: __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySourceProvider>) = ".ctor";
            inst fn _ctor_SecureRandom__cordl_bool1(entropySource: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, predictionResistant: bool) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Crypto+Prng+SP800SecureRandomBuilder+CtrDrbgProvider"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Prng", "SP800SecureRandomBuilder/CtrDrbgProvider", feature = "Org+BouncyCastle+Crypto+Prng+SP800SecureRandomBuilder+CtrDrbgProvider")]
    class SP800SecureRandomBuilder_CtrDrbgProvider: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Prng::IDrbgProvider,
        }
        fields {
            pub mBlockCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>,
            pub mKeySizeInBits: i32,
            pub mNonce: __il::Gc<__il::Il2CppArray<u8>>,
            pub mPersonalizationString: __il::Gc<__il::Il2CppArray<u8>>,
            pub mSecurityStrength: i32,
        }
        methods {
            inst fn Get(entropySource: __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySource>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::Drbg::ISP80090Drbg>;
            ctor fn New(blockCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, keySizeInBits: i32, nonce: __il::Gc<__il::Il2CppArray<u8>>, personalizationString: __il::Gc<__il::Il2CppArray<u8>>, securityStrength: i32);
            inst fn _ctor(blockCipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, keySizeInBits: i32, nonce: __il::Gc<__il::Il2CppArray<u8>>, personalizationString: __il::Gc<__il::Il2CppArray<u8>>, securityStrength: i32) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Crypto+Prng+SP800SecureRandomBuilder+HMacDrbgProvider"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Prng", "SP800SecureRandomBuilder/HMacDrbgProvider", feature = "Org+BouncyCastle+Crypto+Prng+SP800SecureRandomBuilder+HMacDrbgProvider")]
    class SP800SecureRandomBuilder_HMacDrbgProvider: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Prng::IDrbgProvider,
        }
        fields {
            pub mHMac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>,
            pub mNonce: __il::Gc<__il::Il2CppArray<u8>>,
            pub mPersonalizationString: __il::Gc<__il::Il2CppArray<u8>>,
            pub mSecurityStrength: i32,
        }
        methods {
            inst fn Get(entropySource: __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySource>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::Drbg::ISP80090Drbg>;
            ctor fn New(hMac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>, nonce: __il::Gc<__il::Il2CppArray<u8>>, personalizationString: __il::Gc<__il::Il2CppArray<u8>>, securityStrength: i32);
            inst fn _ctor(hMac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>, nonce: __il::Gc<__il::Il2CppArray<u8>>, personalizationString: __il::Gc<__il::Il2CppArray<u8>>, securityStrength: i32) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Crypto+Prng+SP800SecureRandomBuilder+HashDrbgProvider"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Prng", "SP800SecureRandomBuilder/HashDrbgProvider", feature = "Org+BouncyCastle+Crypto+Prng+SP800SecureRandomBuilder+HashDrbgProvider")]
    class SP800SecureRandomBuilder_HashDrbgProvider: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::Prng::IDrbgProvider,
        }
        fields {
            pub mDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub mNonce: __il::Gc<__il::Il2CppArray<u8>>,
            pub mPersonalizationString: __il::Gc<__il::Il2CppArray<u8>>,
            pub mSecurityStrength: i32,
        }
        methods {
            inst fn Get(entropySource: __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySource>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::Drbg::ISP80090Drbg>;
            ctor fn New(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, nonce: __il::Gc<__il::Il2CppArray<u8>>, personalizationString: __il::Gc<__il::Il2CppArray<u8>>, securityStrength: i32);
            inst fn _ctor(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, nonce: __il::Gc<__il::Il2CppArray<u8>>, personalizationString: __il::Gc<__il::Il2CppArray<u8>>, securityStrength: i32) = ".ctor";
        }
    }
}
