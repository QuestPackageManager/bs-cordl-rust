use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crmf+CertificateRequestMessage")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crmf", "CertificateRequestMessage", feature = "Org+BouncyCastle+Crmf+CertificateRequestMessage")]
    class CertificateRequestMessage: __il::Il2CppObject {
        fields {
            pub certReqMsg: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertReqMsg>,
            pub controls: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::Controls>,
        }
        methods {
            inst fn FindControl(_cordl_type: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::AttributeTypeAndValue>;
            inst fn GetCertTemplate() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertTemplate>;
            inst fn GetControl(_cordl_type: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Crmf::IControl>;
            inst fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn HasControl(objectIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> bool;
            inst fn IsValidSigningKeyPop(verifierProvider: __il::Gc<crate::Org::BouncyCastle::Crypto::IVerifierFactoryProvider>) -> bool;
            ctor fn New_CertReqMsg1(certReqMsg: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertReqMsg>);
            ctor fn New_Il2CppArray0(encoded: __il::Gc<__il::Il2CppArray<u8>>);
            static fn ParseBytes(encoding: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertReqMsg>;
            inst fn ToAsn1Structure() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertReqMsg>;
            inst fn _ctor_CertReqMsg1(certReqMsg: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertReqMsg>) = ".ctor";
            inst fn _ctor_Il2CppArray0(encoded: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_HasControls() -> bool;
            inst fn get_HasProofOfPossession() -> bool;
            inst fn get_HasSigningKeyProofOfPossessionWithPkMac() -> bool;
            inst fn get_ProofOfPossession() -> i32;
            inst fn verifySignature(verifierFactoryProvider: __il::Gc<crate::Org::BouncyCastle::Crypto::IVerifierFactoryProvider>, signKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PopoSigningKey>) -> bool;
        }
    }
}
