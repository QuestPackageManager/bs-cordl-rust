use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crmf+CertificateRequestMessageBuilder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crmf", "CertificateRequestMessageBuilder", feature = "Org+BouncyCastle+Crmf+CertificateRequestMessageBuilder")]
    class CertificateRequestMessageBuilder: __il::Il2CppObject {
        fields {
            pub _certReqId: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub _extGenerator: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509ExtensionsGenerator>,
            pub _templateBuilder: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertTemplateBuilder>,
            pub _controls: __il::Gc<crate::System::Collections::IList>,
            pub _popSigner: __il::Gc<crate::Org::BouncyCastle::Crypto::ISignatureFactory>,
            pub _pkMacBuilder: __il::Gc<crate::Org::BouncyCastle::Crmf::PKMacBuilder>,
            pub _password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub _sender: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>,
            pub _popoType: i32,
            pub _popoPrivKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PopoPrivKey>,
            pub _popRaVerified: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Null>,
            pub _agreeMac: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PKMacValue>,
        }
        methods {
            inst fn AddControl(control: __il::Gc<crate::Org::BouncyCastle::Crmf::IControl>) -> __il::Gc<crate::Org::BouncyCastle::Crmf::CertificateRequestMessageBuilder>;
            inst fn AddExtension_Asn1Encodable0(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, critical: bool, value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) -> __il::Gc<crate::Org::BouncyCastle::Crmf::CertificateRequestMessageBuilder> = "AddExtension";
            inst fn AddExtension_Il2CppArray1(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, critical: bool, value: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crmf::CertificateRequestMessageBuilder> = "AddExtension";
            inst fn Build() -> __il::Gc<crate::Org::BouncyCastle::Crmf::CertificateRequestMessage>;
            ctor fn New(certReqId: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            inst fn SetAuthInfoPKMAC(pkmacFactory: __il::Gc<crate::Org::BouncyCastle::Crmf::PKMacBuilder>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>) -> __il::Gc<crate::Org::BouncyCastle::Crmf::CertificateRequestMessageBuilder>;
            inst fn SetAuthInfoSender_GeneralName1(sender: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>) -> __il::Gc<crate::Org::BouncyCastle::Crmf::CertificateRequestMessageBuilder> = "SetAuthInfoSender";
            inst fn SetAuthInfoSender_X509Name0(sender: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>) -> __il::Gc<crate::Org::BouncyCastle::Crmf::CertificateRequestMessageBuilder> = "SetAuthInfoSender";
            inst fn SetIssuer(issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>) -> __il::Gc<crate::Org::BouncyCastle::Crmf::CertificateRequestMessageBuilder>;
            inst fn SetProofOfPossessionAgreeMac(macValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PKMacValue>) -> __il::Gc<crate::Org::BouncyCastle::Crmf::CertificateRequestMessageBuilder>;
            inst fn SetProofOfPossessionRaVerified() -> __il::Gc<crate::Org::BouncyCastle::Crmf::CertificateRequestMessageBuilder>;
            inst fn SetProofOfPossessionSignKeySigner(popoSignatureFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::ISignatureFactory>) -> __il::Gc<crate::Org::BouncyCastle::Crmf::CertificateRequestMessageBuilder>;
            inst fn SetProofOfPossessionSubsequentMessage_SubsequentMessage0(msg: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::SubsequentMessage>) -> __il::Gc<crate::Org::BouncyCastle::Crmf::CertificateRequestMessageBuilder> = "SetProofOfPossessionSubsequentMessage";
            inst fn SetProofOfPossessionSubsequentMessage_i32_SubsequentMessage1(_cordl_type: i32, msg: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::SubsequentMessage>) -> __il::Gc<crate::Org::BouncyCastle::Crmf::CertificateRequestMessageBuilder> = "SetProofOfPossessionSubsequentMessage";
            inst fn SetPublicKey(publicKeyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>) -> __il::Gc<crate::Org::BouncyCastle::Crmf::CertificateRequestMessageBuilder>;
            inst fn SetSerialNumber(serialNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Crmf::CertificateRequestMessageBuilder>;
            inst fn SetSubject(subject: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>) -> __il::Gc<crate::Org::BouncyCastle::Crmf::CertificateRequestMessageBuilder>;
            inst fn SetValidity(notBefore: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>, notAfter: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>) -> __il::Gc<crate::Org::BouncyCastle::Crmf::CertificateRequestMessageBuilder>;
            inst fn _ctor(certReqId: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
        }
    }
}
