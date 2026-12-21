use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+IesEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "IesEngine", feature = "Org+BouncyCastle+Crypto+Engines+IesEngine")]
    class IesEngine: __il::Il2CppObject {
        fields {
            pub agree: __il::Gc<crate::Org::BouncyCastle::Crypto::IBasicAgreement>,
            pub kdf: __il::Gc<crate::Org::BouncyCastle::Crypto::IDerivationFunction>,
            pub mac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>,
            pub cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::BufferedBlockCipher>,
            pub macBuf: __il::Gc<__il::Il2CppArray<u8>>,
            pub forEncryption: bool,
            pub privParam: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>,
            pub pubParam: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>,
            pub param: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::IesParameters>,
        }
        methods {
            inst fn DecryptBlock(in_enc: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32, z: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn EncryptBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32, z: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GenerateKdfBytes(kParam: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KdfParameters>, length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(4) fn Init(forEncryption: bool, privParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, pubParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, iesParameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New_BufferedBlockCipher1(agree: __il::Gc<crate::Org::BouncyCastle::Crypto::IBasicAgreement>, kdf: __il::Gc<crate::Org::BouncyCastle::Crypto::IDerivationFunction>, mac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>, cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::BufferedBlockCipher>);
            ctor fn New_IBasicAgreement_IDerivationFunction_IMac0(agree: __il::Gc<crate::Org::BouncyCastle::Crypto::IBasicAgreement>, kdf: __il::Gc<crate::Org::BouncyCastle::Crypto::IDerivationFunction>, mac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>);
            virtual(5) fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor_BufferedBlockCipher1(agree: __il::Gc<crate::Org::BouncyCastle::Crypto::IBasicAgreement>, kdf: __il::Gc<crate::Org::BouncyCastle::Crypto::IDerivationFunction>, mac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>, cipher: __il::Gc<crate::Org::BouncyCastle::Crypto::BufferedBlockCipher>) = ".ctor";
            inst fn _ctor_IBasicAgreement_IDerivationFunction_IMac0(agree: __il::Gc<crate::Org::BouncyCastle::Crypto::IBasicAgreement>, kdf: __il::Gc<crate::Org::BouncyCastle::Crypto::IDerivationFunction>, mac: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>) = ".ctor";
        }
    }
}
