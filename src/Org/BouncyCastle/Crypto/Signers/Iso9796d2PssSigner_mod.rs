use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Signers+Iso9796d2PssSigner")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Signers", "Iso9796d2PssSigner", feature = "Org+BouncyCastle+Crypto+Signers+Iso9796d2PssSigner")]
    class Iso9796d2PssSigner: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ISigner,
            crate::Org::BouncyCastle::Crypto::ISignerWithRecovery,
        }
        fields {
            pub digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>,
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
            pub standardSalt: __il::Gc<__il::Il2CppArray<u8>>,
            pub hLen: i32,
            pub trailer: i32,
            pub keyBits: i32,
            pub block: __il::Gc<__il::Il2CppArray<u8>>,
            pub mBuf: __il::Gc<__il::Il2CppArray<u8>>,
            pub messageLength: i32,
            pub saltLength: i32,
            pub fullMessage: bool,
            pub recoveredMessage: __il::Gc<__il::Il2CppArray<u8>>,
            pub preSig: __il::Gc<__il::Il2CppArray<u8>>,
            pub preBlock: __il::Gc<__il::Il2CppArray<u8>>,
            pub preMStart: i32,
            pub preTLength: i32,
        }
        consts {
            TrailerImplicit: i32 = 188i32;
            TrailerRipeMD128: i32 = 13004i32;
            TrailerRipeMD160: i32 = 12748i32;
            TrailerSha1: i32 = 13260i32;
            TrailerSha256: i32 = 13516i32;
            TrailerSha384: i32 = 14028i32;
            TrailerSha512: i32 = 13772i32;
            TrailerWhirlpool: i32 = 14284i32;
        }
        methods {
            virtual(18) fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32);
            inst fn ClearBlock(block: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(20) fn GenerateSignature() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetRecoveredMessage() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(22) fn HasFullMessage() -> bool;
            virtual(15) fn Init(forSigning: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            inst fn IsSameAs(a: __il::Gc<__il::Il2CppArray<u8>>, b: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn ItoOSP(i: i32, sp: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn LtoOSP(l: i64, sp: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn MaskGeneratorFunction1(Z: __il::Gc<__il::Il2CppArray<u8>>, zOff: i32, zLen: i32, length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_IAsymmetricBlockCipher_IDigest_i32_1(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, saltLength: i32);
            ctor fn New__cordl_bool0(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, saltLength: i32, isImplicit: bool);
            virtual(19) fn Reset();
            virtual(17) fn Update(input: u8);
            virtual(16) fn UpdateWithRecoveredMessage(signature: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(21) fn VerifySignature(signature: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn _ctor_IAsymmetricBlockCipher_IDigest_i32_1(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, saltLength: i32) = ".ctor";
            inst fn _ctor__cordl_bool0(cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, saltLength: i32, isImplicit: bool) = ".ctor";
            virtual(14) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
