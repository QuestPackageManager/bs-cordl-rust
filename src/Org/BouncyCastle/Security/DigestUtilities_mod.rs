use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Security+DigestUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Security", "DigestUtilities", feature = "Org+BouncyCastle+Security+DigestUtilities")]
    class DigestUtilities: __il::Il2CppObject {
        types {
            #[cfg(feature = "Org+BouncyCastle+Security+DigestUtilities+DigestAlgorithm")]
            pub DigestAlgorithm = crate::Org::BouncyCastle::Security::DigestUtilities_DigestAlgorithm;
        }
        methods {
            static fn CalculateDigest_DerObjectIdentifier0(id: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, input: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "CalculateDigest";
            static fn CalculateDigest_Il2CppString1(algorithm: __il::Gc<__il::Il2CppString>, input: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "CalculateDigest";
            static fn DoFinal_IDigest0(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) -> __il::Gc<__il::Il2CppArray<u8>> = "DoFinal";
            static fn DoFinal_Il2CppArray1(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, input: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "DoFinal";
            static fn GetAlgorithmName(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<__il::Il2CppString>;
            static fn GetDigest_DerObjectIdentifier0(id: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest> = "GetDigest";
            static fn GetDigest_Il2CppString1(algorithm: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest> = "GetDigest";
            static fn GetObjectIdentifier(mechanism: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_Algorithms() -> __il::Gc<crate::System::Collections::ICollection>;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Security+DigestUtilities+DigestAlgorithm")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Security", "DigestUtilities/DigestAlgorithm")]
    enum DigestUtilities_DigestAlgorithm: i32 {
        BLAKE2B_160 = 0i32,
        BLAKE2B_256 = 1i32,
        BLAKE2B_384 = 2i32,
        BLAKE2B_512 = 3i32,
        BLAKE2S_128 = 4i32,
        BLAKE2S_160 = 5i32,
        BLAKE2S_224 = 6i32,
        BLAKE2S_256 = 7i32,
        DSTU7564_256 = 8i32,
        DSTU7564_384 = 9i32,
        DSTU7564_512 = 10i32,
        GOST3411 = 11i32,
        GOST3411_2012_256 = 12i32,
        GOST3411_2012_512 = 13i32,
        KECCAK_224 = 14i32,
        KECCAK_256 = 15i32,
        KECCAK_288 = 16i32,
        KECCAK_384 = 17i32,
        KECCAK_512 = 18i32,
        MD2 = 19i32,
        MD4 = 20i32,
        MD5 = 21i32,
        NONE = 22i32,
        RIPEMD128 = 23i32,
        RIPEMD160 = 24i32,
        RIPEMD256 = 25i32,
        RIPEMD320 = 26i32,
        SHA3_224 = 34i32,
        SHA3_256 = 35i32,
        SHA3_384 = 36i32,
        SHA3_512 = 37i32,
        SHAKE128 = 38i32,
        SHAKE256 = 39i32,
        SHA_1 = 27i32,
        SHA_224 = 28i32,
        SHA_256 = 29i32,
        SHA_384 = 30i32,
        SHA_512 = 31i32,
        SHA_512_224 = 32i32,
        SHA_512_256 = 33i32,
        SM3 = 40i32,
        TIGER = 41i32,
        WHIRLPOOL = 42i32,
    }
}
