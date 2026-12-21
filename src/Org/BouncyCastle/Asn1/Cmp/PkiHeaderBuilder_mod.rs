use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+PkiHeaderBuilder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "PkiHeaderBuilder", feature = "Org+BouncyCastle+Asn1+Cmp+PkiHeaderBuilder")]
    class PkiHeaderBuilder: __il::Il2CppObject {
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
            inst fn AddOptional(v: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>, tagNo: i32, obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            virtual(20) fn Build() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeader>;
            static fn MakeGeneralInfoSeq_Il2CppArray1(generalInfos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::InfoTypeAndValue>>>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence> = "MakeGeneralInfoSeq";
            static fn MakeGeneralInfoSeq_InfoTypeAndValue0(generalInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::InfoTypeAndValue>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence> = "MakeGeneralInfoSeq";
            ctor fn New_DerInteger1(pvno: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, sender: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>, recipient: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>);
            ctor fn New_i32_0(pvno: i32, sender: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>, recipient: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>);
            virtual(16) fn SetFreeText(text: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiFreeText>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeaderBuilder>;
            virtual(19) fn SetGeneralInfo_Asn1Sequence2(seqOfInfoTypeAndValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeaderBuilder> = "SetGeneralInfo";
            virtual(18) fn SetGeneralInfo_Il2CppArray1(genInfos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::InfoTypeAndValue>>>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeaderBuilder> = "SetGeneralInfo";
            virtual(17) fn SetGeneralInfo_InfoTypeAndValue0(genInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::InfoTypeAndValue>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeaderBuilder> = "SetGeneralInfo";
            virtual(4) fn SetMessageTime(_cordl_time: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeaderBuilder>;
            virtual(5) fn SetProtectionAlg(aid: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeaderBuilder>;
            virtual(9) fn SetRecipKID_Asn1OctetString1(kid: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeaderBuilder> = "SetRecipKID";
            virtual(8) fn SetRecipKID_Il2CppArray0(kid: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeaderBuilder> = "SetRecipKID";
            virtual(15) fn SetRecipNonce_Asn1OctetString1(nonce: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeaderBuilder> = "SetRecipNonce";
            virtual(14) fn SetRecipNonce_Il2CppArray0(nonce: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeaderBuilder> = "SetRecipNonce";
            virtual(7) fn SetSenderKID_Asn1OctetString1(kid: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeaderBuilder> = "SetSenderKID";
            virtual(6) fn SetSenderKID_Il2CppArray0(kid: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeaderBuilder> = "SetSenderKID";
            virtual(13) fn SetSenderNonce_Asn1OctetString1(nonce: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeaderBuilder> = "SetSenderNonce";
            virtual(12) fn SetSenderNonce_Il2CppArray0(nonce: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeaderBuilder> = "SetSenderNonce";
            virtual(11) fn SetTransactionID_Asn1OctetString1(tid: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeaderBuilder> = "SetTransactionID";
            virtual(10) fn SetTransactionID_Il2CppArray0(tid: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiHeaderBuilder> = "SetTransactionID";
            inst fn _ctor_DerInteger1(pvno: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, sender: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>, recipient: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>) = ".ctor";
            inst fn _ctor_i32_0(pvno: i32, sender: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>, recipient: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>) = ".ctor";
        }
    }
}
