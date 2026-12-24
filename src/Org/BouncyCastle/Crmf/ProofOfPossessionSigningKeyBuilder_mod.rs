use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crmf+ProofOfPossessionSigningKeyBuilder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crmf", "ProofOfPossessionSigningKeyBuilder", feature = "Org+BouncyCastle+Crmf+ProofOfPossessionSigningKeyBuilder")]
    class ProofOfPossessionSigningKeyBuilder: __il::Il2CppObject {
        fields {
            pub _certRequest: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertRequest>,
            pub _pubKeyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>,
            pub _name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>,
            pub _publicKeyMAC: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PKMacValue>,
        }
        methods {
            inst fn Build(signer: __il::Gc<crate::Org::BouncyCastle::Crypto::ISignatureFactory>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PopoSigningKey>;
            ctor fn New_CertRequest0(certRequest: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertRequest>);
            ctor fn New_SubjectPublicKeyInfo1(pubKeyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>);
            inst fn SetPublicKeyMac(generator: __il::Gc<crate::Org::BouncyCastle::Crmf::PKMacBuilder>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<crate::Org::BouncyCastle::Crmf::ProofOfPossessionSigningKeyBuilder>;
            inst fn SetSender(name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>) -> __il::Gc<crate::Org::BouncyCastle::Crmf::ProofOfPossessionSigningKeyBuilder>;
            inst fn _ctor_CertRequest0(certRequest: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertRequest>) = ".ctor";
            inst fn _ctor_SubjectPublicKeyInfo1(pubKeyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>) = ".ctor";
        }
    }
}
