use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+PollReqContent")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "PollReqContent", feature = "Org+BouncyCastle+Asn1+Cmp+PollReqContent")]
    class PollReqContent: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub content: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            virtual(6) fn GetCertReqIDs() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>>>>>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PollReqContent>;
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            static fn SequenceToDerIntegerArray(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>>>;
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
        }
    }
}
