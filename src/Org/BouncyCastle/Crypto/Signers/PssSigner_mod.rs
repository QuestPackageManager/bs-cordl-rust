use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Signers+PssSigner")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Signers", "PssSigner", feature = "Org+BouncyCastle+Crypto+Signers+PssSigner")]
    class PssSigner: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ISigner,
        }
        fields {
            pub contentDigest1: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub contentDigest2: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub mgfDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>,
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
            pub hLen: i32,
            pub mgfhLen: i32,
            pub sLen: i32,
            pub sSet: bool,
            pub emBits: i32,
            pub salt: __il::Gc<__il::Il2CppArray<u8>>,
            pub mDash: __il::Gc<__il::Il2CppArray<u8>>,
            pub block: __il::Gc<__il::Il2CppArray<u8>>,
            pub trailer: u8,
        }
        consts {
            TrailerImplicit: u8 = 188u8;
        }
        methods {
            virtual(14) fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32);
            inst fn ClearBlock(block: __il::Gc<__il::Il2CppArray<u8>>);
            static fn CreateRawSigner_IAsymmetricBlockCipher_IDigest0(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Signers::PssSigner> = "CreateRawSigner";
            static fn CreateRawSigner_IDigest_i32_u8_1(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, contentDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, mgfDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, saltLen: i32, trailer: u8) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Signers::PssSigner> = "CreateRawSigner";
            virtual(16) fn GenerateSignature() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(12) fn Init(forSigning: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            inst fn ItoOSP(i: i32, sp: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn MaskGeneratorFunction1(Z: __il::Gc<__il::Il2CppArray<u8>>, zOff: i32, zLen: i32, length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_IAsymmetricBlockCipher_IDigest0(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>);
            ctor fn New_IDigest_IDigest_i32_Il2CppArray_u8_7(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, contentDigest1: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, contentDigest2: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, mgfDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, saltLen: i32, salt: __il::Gc<__il::Il2CppArray<u8>>, trailer: u8);
            ctor fn New_IDigest_Il2CppArray4(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, contentDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, mgfDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, salt: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_IDigest_i32_3(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, contentDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, mgfDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, saltLen: i32);
            ctor fn New_IDigest_i32_u8_6(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, contentDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, mgfDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, saltLen: i32, trailer: u8);
            ctor fn New_Il2CppArray2(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, salt: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_i32_1(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, saltLen: i32);
            ctor fn New_i32_u8_5(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, saltLen: i32, trailer: u8);
            virtual(15) fn Reset();
            virtual(13) fn Update(input: u8);
            virtual(17) fn VerifySignature(signature: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn _ctor_IAsymmetricBlockCipher_IDigest0(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) = ".ctor";
            inst fn _ctor_IDigest_IDigest_i32_Il2CppArray_u8_7(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, contentDigest1: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, contentDigest2: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, mgfDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, saltLen: i32, salt: __il::Gc<__il::Il2CppArray<u8>>, trailer: u8) = ".ctor";
            inst fn _ctor_IDigest_Il2CppArray4(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, contentDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, mgfDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, salt: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_IDigest_i32_3(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, contentDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, mgfDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, saltLen: i32) = ".ctor";
            inst fn _ctor_IDigest_i32_u8_6(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, contentDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, mgfDigest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, saltLen: i32, trailer: u8) = ".ctor";
            inst fn _ctor_Il2CppArray2(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, salt: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_i32_1(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, saltLen: i32) = ".ctor";
            inst fn _ctor_i32_u8_5(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, saltLen: i32, trailer: u8) = ".ctor";
            virtual(11) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
