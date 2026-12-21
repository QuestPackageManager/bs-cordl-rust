use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Tsp+TimeStampResp")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Tsp", "TimeStampResp", feature = "Org+BouncyCastle+Asn1+Tsp+TimeStampResp")]
    class TimeStampResp: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub pkiStatusInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo>,
            pub timeStampToken: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Tsp::TimeStampResp>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_PkiStatusInfo_ContentInfo1(pkiStatusInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo>, timeStampToken: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_PkiStatusInfo_ContentInfo1(pkiStatusInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo>, timeStampToken: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>) = ".ctor";
            inst fn get_Status() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo>;
            inst fn get_TimeStampToken() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>;
        }
    }
}
