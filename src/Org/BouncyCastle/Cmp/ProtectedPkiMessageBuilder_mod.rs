use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cmp+ProtectedPkiMessageBuilder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cmp", "ProtectedPkiMessageBuilder", feature = "Org+BouncyCastle+Cmp+ProtectedPkiMessageBuilder")]
    class ProtectedPkiMessageBuilder: __il::Il2CppObject {
        fields {
            pub hdrBuilBuilder: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeaderBuilder>,
            pub body: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiBody>,
            pub generalInfos: __il::Gc<crate::System::Collections::IList>,
            pub extraCerts: __il::Gc<crate::System::Collections::IList>,
        }
        methods {
            inst fn AddCmpCertificate(certificate: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) -> __il::Gc<crate::Org::BouncyCastle::Cmp::ProtectedPkiMessageBuilder>;
            inst fn AddGeneralInfo(genInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::InfoTypeAndValue>) -> __il::Gc<crate::Org::BouncyCastle::Cmp::ProtectedPkiMessageBuilder>;
            inst fn Build_IMacFactory1(factory: __il::Gc<crate::Org::BouncyCastle::Crypto::IMacFactory>) -> __il::Gc<crate::Org::BouncyCastle::Cmp::ProtectedPkiMessage> = "Build";
            inst fn Build_ISignatureFactory0(signatureFactory: __il::Gc<crate::Org::BouncyCastle::Crypto::ISignatureFactory>) -> __il::Gc<crate::Org::BouncyCastle::Cmp::ProtectedPkiMessage> = "Build";
            inst fn CalculateSignature(signer: __il::Gc<crate::Org::BouncyCastle::Crypto::IStreamCalculator>, header: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeader>, body: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiBody>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn FinalizeHeader(algorithmIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>);
            inst fn FinalizeMessage(header: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeader>, protection: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>) -> __il::Gc<crate::Org::BouncyCastle::Cmp::ProtectedPkiMessage>;
            ctor fn New_GeneralName0(sender: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>, recipient: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>);
            ctor fn New_i32_GeneralName1(pvno: i32, sender: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>, recipient: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>);
            inst fn SetBody(body: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiBody>) -> __il::Gc<crate::Org::BouncyCastle::Cmp::ProtectedPkiMessageBuilder>;
            inst fn SetFreeText(freeText: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiFreeText>) -> __il::Gc<crate::Org::BouncyCastle::Cmp::ProtectedPkiMessageBuilder>;
            inst fn SetMessageTime(generalizedTime: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>) -> __il::Gc<crate::Org::BouncyCastle::Cmp::ProtectedPkiMessageBuilder>;
            inst fn SetRecipKID(id: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Cmp::ProtectedPkiMessageBuilder>;
            inst fn SetRecipNonce(nonce: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Cmp::ProtectedPkiMessageBuilder>;
            inst fn SetSenderKID(id: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Cmp::ProtectedPkiMessageBuilder>;
            inst fn SetSenderNonce(nonce: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Cmp::ProtectedPkiMessageBuilder>;
            inst fn SetTransactionId(tid: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Cmp::ProtectedPkiMessageBuilder>;
            inst fn _ctor_GeneralName0(sender: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>, recipient: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>) = ".ctor";
            inst fn _ctor_i32_GeneralName1(pvno: i32, sender: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>, recipient: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>) = ".ctor";
        }
    }
}
