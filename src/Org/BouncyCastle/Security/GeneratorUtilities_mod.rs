use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Security+GeneratorUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Security", "GeneratorUtilities", feature = "Org+BouncyCastle+Security+GeneratorUtilities")]
    class GeneratorUtilities: __il::Il2CppObject {
        methods {
            static fn AddDefaultKeySizeEntries(_cordl_size: i32, algorithms: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            static fn AddHMacKeyGenerator(algorithm: __il::Gc<__il::Il2CppString>, aliases: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            static fn AddKgAlgorithm(canonicalName: __il::Gc<__il::Il2CppString>, aliases: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            static fn AddKpgAlgorithm(canonicalName: __il::Gc<__il::Il2CppString>, aliases: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            static fn FindDefaultKeySize(canonicalName: __il::Gc<__il::Il2CppString>) -> i32;
            static fn GetCanonicalKeyGeneratorAlgorithm(algorithm: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetCanonicalKeyPairGeneratorAlgorithm(algorithm: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetDefaultKeySize_DerObjectIdentifier0(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> i32 = "GetDefaultKeySize";
            static fn GetDefaultKeySize_Il2CppString1(algorithm: __il::Gc<__il::Il2CppString>) -> i32 = "GetDefaultKeySize";
            static fn GetKeyGenerator_DerObjectIdentifier0(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::CipherKeyGenerator> = "GetKeyGenerator";
            static fn GetKeyGenerator_Il2CppString1(algorithm: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::CipherKeyGenerator> = "GetKeyGenerator";
            static fn GetKeyPairGenerator_DerObjectIdentifier0(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricCipherKeyPairGenerator> = "GetKeyPairGenerator";
            static fn GetKeyPairGenerator_Il2CppString1(algorithm: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IAsymmetricCipherKeyPairGenerator> = "GetKeyPairGenerator";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
