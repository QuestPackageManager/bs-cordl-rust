use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Ocsp+OcspRequest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Ocsp", "OcspRequest", feature = "Org+BouncyCastle+Asn1+Ocsp+OcspRequest")]
    class OcspRequest: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub tbsRequest: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::TbsRequest>,
            pub optionalSignature: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::Signature>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::OcspRequest> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::OcspRequest> = "GetInstance";
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_TbsRequest_Signature0(tbsRequest: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::TbsRequest>, optionalSignature: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::Signature>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_TbsRequest_Signature0(tbsRequest: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::TbsRequest>, optionalSignature: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::Signature>) = ".ctor";
            inst fn get_OptionalSignature() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::Signature>;
            inst fn get_TbsRequest() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::TbsRequest>;
        }
    }
}
