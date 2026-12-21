use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Crmf+PopoSigningKeyInput")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Crmf", "PopoSigningKeyInput", feature = "Org+BouncyCastle+Asn1+Crmf+PopoSigningKeyInput")]
    class PopoSigningKeyInput: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub sender: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>,
            pub publicKeyMac: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PKMacValue>,
            pub publicKey: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PopoSigningKeyInput>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_GeneralName_SubjectPublicKeyInfo1(sender: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>, spki: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>);
            ctor fn New_PKMacValue_SubjectPublicKeyInfo2(pkmac: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PKMacValue>, spki: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_GeneralName_SubjectPublicKeyInfo1(sender: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>, spki: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>) = ".ctor";
            inst fn _ctor_PKMacValue_SubjectPublicKeyInfo2(pkmac: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PKMacValue>, spki: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>) = ".ctor";
            virtual(8) fn get_PublicKey() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>;
            virtual(7) fn get_PublicKeyMac() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::PKMacValue>;
            virtual(6) fn get_Sender() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>;
        }
    }
}
