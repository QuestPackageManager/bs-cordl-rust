use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Security+PbeUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Security", "PbeUtilities", feature = "Org+BouncyCastle+Security+PbeUtilities")]
    class PbeUtilities: __il::Il2CppObject {
        consts {
            OpenSsl: &'static str = "OpenSsl";
            Pkcs12: &'static str = "Pkcs12";
            Pkcs5S1: &'static str = "Pkcs5S1";
            Pkcs5S2: &'static str = "Pkcs5S2";
        }
        methods {
            static fn CreateEngine_AlgorithmIdentifier1(algID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) -> __il::Gc<__il::Il2CppObject> = "CreateEngine";
            static fn CreateEngine_DerObjectIdentifier0(algorithmOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<__il::Il2CppObject> = "CreateEngine";
            static fn CreateEngine_Il2CppString2(algorithm: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "CreateEngine";
            static fn FixDesParity(mechanism: __il::Gc<__il::Il2CppString>, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>;
            static fn GenerateAlgorithmParameters_DerObjectIdentifier_DerObjectIdentifier_Il2CppArray_i32_SecureRandom2(cipherAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, hashAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32, secureRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable> = "GenerateAlgorithmParameters";
            static fn GenerateAlgorithmParameters_DerObjectIdentifier_Il2CppArray_i32_0(algorithmOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable> = "GenerateAlgorithmParameters";
            static fn GenerateAlgorithmParameters_Il2CppString_Il2CppArray_i32_1(algorithm: __il::Gc<__il::Il2CppString>, salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable> = "GenerateAlgorithmParameters";
            static fn GenerateCipherParameters_AlgorithmIdentifier2(algID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters> = "GenerateCipherParameters";
            static fn GenerateCipherParameters_AlgorithmIdentifier__cordl_bool3(algID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, wrongPkcs12Zero: bool) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters> = "GenerateCipherParameters";
            static fn GenerateCipherParameters_DerObjectIdentifier_Asn1Encodable0(algorithmOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, pbeParameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters> = "GenerateCipherParameters";
            static fn GenerateCipherParameters_DerObjectIdentifier__cordl_bool_Asn1Encodable1(algorithmOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, wrongPkcs12Zero: bool, pbeParameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters> = "GenerateCipherParameters";
            static fn GenerateCipherParameters_Il2CppString_Asn1Encodable4(algorithm: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, pbeParameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters> = "GenerateCipherParameters";
            static fn GenerateCipherParameters_Il2CppString__cordl_bool_Asn1Encodable5(algorithm: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, wrongPkcs12Zero: bool, pbeParameters: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters> = "GenerateCipherParameters";
            static fn GetEncodingName(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<__il::Il2CppString>;
            static fn GetObjectIdentifier(mechanism: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            static fn IsOpenSsl(algorithm: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsPbeAlgorithm(algorithm: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsPkcs12(algorithm: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsPkcs5Scheme1(algorithm: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsPkcs5Scheme2(algorithm: __il::Gc<__il::Il2CppString>) -> bool;
            static fn MakePbeGenerator(_cordl_type: __il::Gc<__il::Il2CppString>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, key: __il::Gc<__il::Il2CppArray<u8>>, salt: __il::Gc<__il::Il2CppArray<u8>>, iterationCount: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::PbeParametersGenerator>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_Algorithms() -> __il::Gc<crate::System::Collections::ICollection>;
        }
    }
}
