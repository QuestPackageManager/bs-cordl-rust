use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Security+AgreementUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Security", "AgreementUtilities", feature = "Org+BouncyCastle+Security+AgreementUtilities")]
    class AgreementUtilities: __il::Il2CppObject {
        methods {
            static fn GetAlgorithmName(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<__il::Il2CppString>;
            static fn GetBasicAgreementWithKdf_DerObjectIdentifier0(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, wrapAlgorithm: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBasicAgreement> = "GetBasicAgreementWithKdf";
            static fn GetBasicAgreementWithKdf_Il2CppString1(agreeAlgorithm: __il::Gc<__il::Il2CppString>, wrapAlgorithm: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBasicAgreement> = "GetBasicAgreementWithKdf";
            static fn GetBasicAgreement_DerObjectIdentifier0(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBasicAgreement> = "GetBasicAgreement";
            static fn GetBasicAgreement_Il2CppString1(algorithm: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IBasicAgreement> = "GetBasicAgreement";
            static fn GetMechanism(algorithm: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetRawAgreement_DerObjectIdentifier0(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IRawAgreement> = "GetRawAgreement";
            static fn GetRawAgreement_Il2CppString1(algorithm: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IRawAgreement> = "GetRawAgreement";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
