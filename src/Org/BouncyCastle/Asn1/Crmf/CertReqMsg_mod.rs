use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Crmf+CertReqMsg")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Crmf", "CertReqMsg", feature = "Org+BouncyCastle+Asn1+Crmf+CertReqMsg")]
    class CertReqMsg: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub certReq: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertRequest>,
            pub popo: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::ProofOfPossession>,
            pub regInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertReqMsg> = "GetInstance";
            static fn GetInstance_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertReqMsg> = "GetInstance";
            virtual(8) fn GetRegInfo() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::AttributeTypeAndValue>>>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_CertRequest_ProofOfPossession_Il2CppArray1(certReq: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertRequest>, popo: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::ProofOfPossession>, regInfo: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::AttributeTypeAndValue>>>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_CertRequest_ProofOfPossession_Il2CppArray1(certReq: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertRequest>, popo: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::ProofOfPossession>, regInfo: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::AttributeTypeAndValue>>>) = ".ctor";
            virtual(6) fn get_CertReq() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertRequest>;
            virtual(7) fn get_Popo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::ProofOfPossession>;
        }
    }
}
