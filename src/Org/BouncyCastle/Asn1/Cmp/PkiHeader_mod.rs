use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+PkiHeader")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "PkiHeader", feature = "Org+BouncyCastle+Asn1+Cmp+PkiHeader")]
    class PkiHeader: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub pvno: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub sender: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>,
            pub recipient: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>,
            pub messageTime: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>,
            pub protectionAlg: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub senderKID: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
            pub recipKID: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
            pub transactionID: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
            pub senderNonce: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
            pub recipNonce: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
            pub freeText: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiFreeText>,
            pub generalInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            virtual(17) fn GetGeneralInfo() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::InfoTypeAndValue>>>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeader>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerInteger_GeneralName_GeneralName2(pvno: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, sender: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>, recipient: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>);
            ctor fn New_i32_GeneralName_GeneralName1(pvno: i32, sender: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>, recipient: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerInteger_GeneralName_GeneralName2(pvno: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, sender: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>, recipient: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>) = ".ctor";
            inst fn _ctor_i32_GeneralName_GeneralName1(pvno: i32, sender: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>, recipient: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>) = ".ctor";
            virtual(16) fn get_FreeText() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiFreeText>;
            virtual(9) fn get_MessageTime() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>;
            virtual(10) fn get_ProtectionAlg() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            virtual(6) fn get_Pvno() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            virtual(12) fn get_RecipKID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
            virtual(15) fn get_RecipNonce() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
            virtual(8) fn get_Recipient() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>;
            virtual(7) fn get_Sender() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>;
            virtual(11) fn get_SenderKID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
            virtual(14) fn get_SenderNonce() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
            virtual(13) fn get_TransactionID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
        }
    }
}
