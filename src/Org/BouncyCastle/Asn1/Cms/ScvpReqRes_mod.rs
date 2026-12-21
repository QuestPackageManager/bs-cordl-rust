use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+ScvpReqRes")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "ScvpReqRes", feature = "Org+BouncyCastle+Asn1+Cms+ScvpReqRes")]
    class ScvpReqRes: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub request: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>,
            pub response: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ScvpReqRes>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_ContentInfo1(response: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>);
            ctor fn New_ContentInfo_ContentInfo2(request: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>, response: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_ContentInfo1(response: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>) = ".ctor";
            inst fn _ctor_ContentInfo_ContentInfo2(request: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>, response: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>) = ".ctor";
            virtual(6) fn get_Request() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>;
            virtual(7) fn get_Response() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>;
        }
    }
}
