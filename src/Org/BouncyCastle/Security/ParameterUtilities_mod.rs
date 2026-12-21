use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Security+ParameterUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Security", "ParameterUtilities", feature = "Org+BouncyCastle+Security+ParameterUtilities")]
    class ParameterUtilities: __il::Il2CppObject {
        methods {
            static fn AddAlgorithm(canonicalName: __il::Gc<__il::Il2CppString>, aliases: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            static fn AddBasicIVSizeEntries(_cordl_size: i32, algorithms: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            static fn CreateIV(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, ivLength: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn CreateIVOctetString(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, ivLength: i32) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
            static fn CreateKeyParameter_DerObjectIdentifier0(algOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, keyBytes: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter> = "CreateKeyParameter";
            static fn CreateKeyParameter_DerObjectIdentifier_i32_i32_2(algOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, keyBytes: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter> = "CreateKeyParameter";
            static fn CreateKeyParameter_Il2CppString1(algorithm: __il::Gc<__il::Il2CppString>, keyBytes: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter> = "CreateKeyParameter";
            static fn CreateKeyParameter_Il2CppString_i32_i32_3(algorithm: __il::Gc<__il::Il2CppString>, keyBytes: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter> = "CreateKeyParameter";
            static fn FindBasicIVSize(canonicalName: __il::Gc<__il::Il2CppString>) -> i32;
            static fn GenerateParameters_DerObjectIdentifier0(algID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable> = "GenerateParameters";
            static fn GenerateParameters_Il2CppString1(algorithm: __il::Gc<__il::Il2CppString>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable> = "GenerateParameters";
            static fn GetCanonicalAlgorithmName(algorithm: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetCipherParameters_DerObjectIdentifier0(algOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, key: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, asn1Params: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters> = "GetCipherParameters";
            static fn GetCipherParameters_Il2CppString1(algorithm: __il::Gc<__il::Il2CppString>, key: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, asn1Params: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters> = "GetCipherParameters";
            ctor fn New();
            static fn WithRandom(cp: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>;
            inst fn _ctor() = ".ctor";
        }
    }
}
