use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Encodings+Pkcs1Encoding")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Encodings", "Pkcs1Encoding", feature = "Org+BouncyCastle+Crypto+Encodings+Pkcs1Encoding")]
    class Pkcs1Encoding: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher,
        }
        fields {
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
            pub engine: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>,
            pub forEncryption: bool,
            pub forPrivateKey: bool,
            pub useStrictLength: bool,
            pub pLen: i32,
            pub fallback: __il::Gc<__il::Il2CppArray<u8>>,
            pub blockBuffer: __il::Gc<__il::Il2CppArray<u8>>,
        }
        consts {
            HeaderLength: i32 = 10i32;
            StrictLengthEnabledProperty: &'static str = "Org.BouncyCastle.Pkcs1.Strict";
        }
        methods {
            static fn CheckPkcs1Encoding(encoded: __il::Gc<__il::Il2CppArray<u8>>, pLen: i32) -> i32;
            inst fn DecodeBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn DecodeBlockOrRandom(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn EncodeBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn FindStart(_cordl_type: u8, block: __il::Gc<__il::Il2CppArray<u8>>) -> i32;
            inst fn GetInputBlockSize() -> i32;
            inst fn GetOutputBlockSize() -> i32;
            inst fn GetUnderlyingCipher() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>;
            inst fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New_IAsymmetricBlockCipher0(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>);
            ctor fn New_Il2CppArray2(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, fallback: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_i32_1(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, pLen: i32);
            inst fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor_IAsymmetricBlockCipher0(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>) = ".ctor";
            inst fn _ctor_Il2CppArray2(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, fallback: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_i32_1(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, pLen: i32) = ".ctor";
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            static fn get_StrictLengthEnabled() -> bool;
            static fn set_StrictLengthEnabled(value: bool);
        }
    }
}
