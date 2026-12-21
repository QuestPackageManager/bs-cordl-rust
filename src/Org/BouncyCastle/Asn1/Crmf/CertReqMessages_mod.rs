use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Crmf+CertReqMessages")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Crmf", "CertReqMessages", feature = "Org+BouncyCastle+Asn1+Crmf+CertReqMessages")]
    class CertReqMessages: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub content: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertReqMessages>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Il2CppArray1(msgs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertReqMsg>>>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            virtual(6) fn ToCertReqMsgArray() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertReqMsg>>>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Il2CppArray1(msgs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertReqMsg>>>) = ".ctor";
        }
    }
}
