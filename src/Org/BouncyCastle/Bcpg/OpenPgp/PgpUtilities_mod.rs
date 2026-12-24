use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpUtilities", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpUtilities")]
    class PgpUtilities: __il::Il2CppObject {
        consts {
            ReadAhead: i32 = 60i32;
        }
        methods {
            static fn CreateWrapper(encAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IWrapper>;
            static fn DoMakeKeyFromPassPhrase(algorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, s2k: __il::Gc<crate::Org::BouncyCastle::Bcpg::S2k>, rawPassPhrase: __il::Gc<__il::Il2CppArray<u8>>, clearPassPhrase: bool) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>;
            static fn DsaSigToMpi(encoding: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::MPInteger>>>;
            static fn EncodePassPhrase(passPhrase: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, utf8: bool) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GenerateIV(length: i32, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GenerateS2k(hashAlgorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag, s2kCount: i32, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::S2k>;
            static fn GetDecoderStream(inputStream: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::System::IO::Stream>;
            static fn GetDigestName(hashAlgorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag) -> __il::Gc<__il::Il2CppString>;
            static fn GetKeySize(algorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag) -> i32;
            static fn GetSignatureName(keyAlgorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, hashAlgorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag) -> __il::Gc<__il::Il2CppString>;
            static fn GetSymmetricCipherName(algorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag) -> __il::Gc<__il::Il2CppString>;
            static fn IsPossiblyBase64(ch: i32) -> bool;
            static fn MakeKey(algorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, keyBytes: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>;
            static fn MakeKeyFromPassPhrase(algorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, s2k: __il::Gc<crate::Org::BouncyCastle::Bcpg::S2k>, passPhrase: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>;
            static fn MakeKeyFromPassPhraseRaw(algorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, s2k: __il::Gc<crate::Org::BouncyCastle::Bcpg::S2k>, rawPassPhrase: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>;
            static fn MakeKeyFromPassPhraseUtf8(algorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, s2k: __il::Gc<crate::Org::BouncyCastle::Bcpg::S2k>, passPhrase: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>;
            static fn MakeRandomKey(algorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>;
            ctor fn New();
            static fn PipeFileContents(file: __il::Gc<crate::System::IO::FileInfo>, pOut: __il::Gc<crate::System::IO::Stream>, bufSize: i32);
            static fn RsaSigToMpi(encoding: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::MPInteger>>>;
            static fn WriteFileToLiteralData_Il2CppArray1(output: __il::Gc<crate::System::IO::Stream>, fileType: __il::Il2CppChar, file: __il::Gc<crate::System::IO::FileInfo>, buffer: __il::Gc<__il::Il2CppArray<u8>>) = "WriteFileToLiteralData";
            static fn WriteFileToLiteralData_Stream_Il2CppChar_FileInfo0(output: __il::Gc<crate::System::IO::Stream>, fileType: __il::Il2CppChar, file: __il::Gc<crate::System::IO::FileInfo>) = "WriteFileToLiteralData";
            inst fn _ctor() = ".ctor";
        }
    }
}
