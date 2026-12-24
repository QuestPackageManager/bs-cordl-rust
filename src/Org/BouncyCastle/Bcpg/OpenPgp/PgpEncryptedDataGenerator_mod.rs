use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpEncryptedDataGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpEncryptedDataGenerator", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpEncryptedDataGenerator")]
    class PgpEncryptedDataGenerator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Bcpg::OpenPgp::IStreamGenerator,
        }
        fields {
            pub pOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>,
            pub cOut: __il::Gc<crate::Org::BouncyCastle::Crypto::IO::CipherStream>,
            pub c: __il::Gc<crate::Org::BouncyCastle::Crypto::IBufferedCipher>,
            pub withIntegrityPacket: bool,
            pub oldFormat: bool,
            pub digestOut: __il::Gc<crate::Org::BouncyCastle::Crypto::IO::DigestStream>,
            pub methods: __il::Gc<crate::System::Collections::IList>,
            pub defAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag,
            pub _cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpEncryptedDataGenerator+EncMethod")]
            pub EncMethod = crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpEncryptedDataGenerator_EncMethod;
            #[cfg(feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpEncryptedDataGenerator+PbeMethod")]
            pub PbeMethod = crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpEncryptedDataGenerator_PbeMethod;
            #[cfg(feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpEncryptedDataGenerator+PubMethod")]
            pub PubMethod = crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpEncryptedDataGenerator_PubMethod;
        }
        methods {
            inst fn AddCheckSum(sessionInfo: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn AddMethodRaw(rawPassPhrase: __il::Gc<__il::Il2CppArray<u8>>, s2kDigest: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag);
            inst fn AddMethodUtf8(passPhrase: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, s2kDigest: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag);
            inst fn AddMethod_Il2CppArray0(passPhrase: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) = "AddMethod";
            inst fn AddMethod_Il2CppArray_HashAlgorithmTag1(passPhrase: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, s2kDigest: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag) = "AddMethod";
            inst fn AddMethod_PgpPublicKey2(key: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>) = "AddMethod";
            inst fn AddMethod_PgpPublicKey__cordl_bool3(key: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>, sessionKeyObfuscation: bool) = "AddMethod";
            inst fn Close();
            inst fn CreateSessionInfo(algorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn DoAddMethod(rawPassPhrase: __il::Gc<__il::Il2CppArray<u8>>, clearPassPhrase: bool, s2kDigest: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag);
            ctor fn New_SecureRandom2(encAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, _cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            ctor fn New_SecureRandom__cordl_bool4(encAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, _cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, oldFormat: bool);
            ctor fn New_SymmetricKeyAlgorithmTag0(encAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag);
            ctor fn New__cordl_bool1(encAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, withIntegrityPacket: bool);
            ctor fn New__cordl_bool_SecureRandom3(encAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, withIntegrityPacket: bool, _cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            inst fn Open_Il2CppArray2(outStr: __il::Gc<crate::System::IO::Stream>, buffer: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::IO::Stream> = "Open";
            inst fn Open_i64_1(outStr: __il::Gc<crate::System::IO::Stream>, length: i64) -> __il::Gc<crate::System::IO::Stream> = "Open";
            inst fn Open_i64_Il2CppArray0(outStr: __il::Gc<crate::System::IO::Stream>, length: i64, buffer: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::IO::Stream> = "Open";
            inst fn _ctor_SecureRandom2(encAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, _cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
            inst fn _ctor_SecureRandom__cordl_bool4(encAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, _cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, oldFormat: bool) = ".ctor";
            inst fn _ctor_SymmetricKeyAlgorithmTag0(encAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag) = ".ctor";
            inst fn _ctor__cordl_bool1(encAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, withIntegrityPacket: bool) = ".ctor";
            inst fn _ctor__cordl_bool_SecureRandom3(encAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, withIntegrityPacket: bool, _cordl_rand: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpEncryptedDataGenerator+EncMethod")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpEncryptedDataGenerator/EncMethod", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpEncryptedDataGenerator+EncMethod")]
    class PgpEncryptedDataGenerator_EncMethod: crate::Org::BouncyCastle::Bcpg::ContainedPacket, contract = PgpEncryptedDataGenerator_EncMethod_Methods {
        fields {
            pub sessionInfo: __il::Gc<__il::Il2CppArray<u8>>,
            pub encAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag,
            pub key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>,
        }
        methods {
            abstract(5) fn AddSessionInfo(si: __il::Gc<__il::Il2CppArray<u8>>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpEncryptedDataGenerator+PbeMethod")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpEncryptedDataGenerator/PbeMethod", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpEncryptedDataGenerator+PbeMethod")]
    class PgpEncryptedDataGenerator_PbeMethod: crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpEncryptedDataGenerator_EncMethod {
        fields {
            pub s2k: __il::Gc<crate::Org::BouncyCastle::Bcpg::S2k>,
        }
        methods {
            virtual(5) fn AddSessionInfo(si: __il::Gc<__il::Il2CppArray<u8>>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            virtual(4) fn Encode(pOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>);
            inst fn GetKey() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>;
            ctor fn New(encAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, s2k: __il::Gc<crate::Org::BouncyCastle::Bcpg::S2k>, key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>);
            inst fn _ctor(encAlgorithm: crate::Org::BouncyCastle::Bcpg::SymmetricKeyAlgorithmTag, s2k: __il::Gc<crate::Org::BouncyCastle::Bcpg::S2k>, key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpEncryptedDataGenerator+PubMethod")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpEncryptedDataGenerator/PubMethod", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpEncryptedDataGenerator+PubMethod")]
    class PgpEncryptedDataGenerator_PubMethod: crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpEncryptedDataGenerator_EncMethod {
        fields {
            pub pubKey: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>,
            pub sessionKeyObfuscation: bool,
            pub data: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<u8>>>>,
        }
        methods {
            virtual(5) fn AddSessionInfo(sessionInfo: __il::Gc<__il::Il2CppArray<u8>>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            inst fn ConvertToEncodedMpi(encryptedSessionInfo: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(4) fn Encode(pOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>);
            inst fn EncryptSessionInfo(sessionInfo: __il::Gc<__il::Il2CppArray<u8>>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(pubKey: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>, sessionKeyObfuscation: bool);
            inst fn ProcessSessionInfo(encryptedSessionInfo: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<u8>>>>;
            inst fn _ctor(pubKey: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>, sessionKeyObfuscation: bool) = ".ctor";
        }
    }
}
