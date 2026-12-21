use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Encodings+OaepEncoding")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Encodings", "OaepEncoding", feature = "Org+BouncyCastle+Crypto+Encodings+OaepEncoding")]
    class OaepEncoding: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher,
        }
        fields {
            pub defHash: __il::Gc<__il::Il2CppArray<u8>>,
            pub mgf1Hash: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub engine: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>,
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
            pub forEncryption: bool,
        }
        methods {
            inst fn DecodeBlock(inBytes: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn EncodeBlock(inBytes: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetInputBlockSize() -> i32;
            inst fn GetOutputBlockSize() -> i32;
            inst fn GetUnderlyingCipher() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>;
            inst fn Init(forEncryption: bool, param: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            inst fn ItoOSP(i: i32, sp: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_IAsymmetricBlockCipher0(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>);
            ctor fn New_IDigest1(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, hash: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>);
            ctor fn New_IDigest_IDigest_Il2CppArray3(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, hash: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, mgf1Hash: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, encodingParams: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_IDigest_Il2CppArray2(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, hash: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, encodingParams: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn ProcessBlock(inBytes: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor_IAsymmetricBlockCipher0(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>) = ".ctor";
            inst fn _ctor_IDigest1(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, hash: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) = ".ctor";
            inst fn _ctor_IDigest_IDigest_Il2CppArray3(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, hash: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, mgf1Hash: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, encodingParams: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_IDigest_Il2CppArray2(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, hash: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, encodingParams: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            inst fn maskGeneratorFunction1(Z: __il::Gc<__il::Il2CppArray<u8>>, zOff: i32, zLen: i32, length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
