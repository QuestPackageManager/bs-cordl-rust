use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+OriginatorInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "OriginatorInfo", feature = "Org+BouncyCastle+Asn1+Cms+OriginatorInfo")]
    class OriginatorInfo: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub certs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
            pub crls: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorInfo> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorInfo> = "GetInstance";
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Asn1Set_Asn1Set0(certs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, crls: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Asn1Set_Asn1Set0(certs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, crls: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>) = ".ctor";
            inst fn get_Certificates() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>;
            inst fn get_Crls() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>;
        }
    }
}
