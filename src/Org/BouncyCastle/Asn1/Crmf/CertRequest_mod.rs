use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Crmf+CertRequest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Crmf", "CertRequest", feature = "Org+BouncyCastle+Asn1+Crmf+CertRequest")]
    class CertRequest: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub certReqId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub certTemplate: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertTemplate>,
            pub controls: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::Controls>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertRequest>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerInteger_CertTemplate_Controls2(certReqId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, certTemplate: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertTemplate>, controls: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::Controls>);
            ctor fn New_i32_CertTemplate_Controls1(certReqId: i32, certTemplate: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertTemplate>, controls: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::Controls>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerInteger_CertTemplate_Controls2(certReqId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, certTemplate: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertTemplate>, controls: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::Controls>) = ".ctor";
            inst fn _ctor_i32_CertTemplate_Controls1(certReqId: i32, certTemplate: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertTemplate>, controls: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::Controls>) = ".ctor";
            virtual(6) fn get_CertReqID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            virtual(7) fn get_CertTemplate() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertTemplate>;
            virtual(8) fn get_Controls() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::Controls>;
        }
    }
}
