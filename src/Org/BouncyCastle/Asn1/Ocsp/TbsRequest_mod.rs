use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Ocsp+TbsRequest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Ocsp", "TbsRequest", feature = "Org+BouncyCastle+Asn1+Ocsp+TbsRequest")]
    class TbsRequest: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub requestorName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>,
            pub requestList: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
            pub requestExtensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>,
            pub versionSet: bool,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::TbsRequest> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::TbsRequest> = "GetInstance";
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_GeneralName_Asn1Sequence_X509Extensions0(requestorName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>, requestList: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>, requestExtensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_GeneralName_Asn1Sequence_X509Extensions0(requestorName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>, requestList: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>, requestExtensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) = ".ctor";
            inst fn get_RequestExtensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            inst fn get_RequestList() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>;
            inst fn get_RequestorName() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>;
            inst fn get_Version() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
