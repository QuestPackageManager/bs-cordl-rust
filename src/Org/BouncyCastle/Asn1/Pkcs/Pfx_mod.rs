use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Pkcs+Pfx")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Pkcs", "Pfx", feature = "Org+BouncyCastle+Asn1+Pkcs+Pfx")]
    class Pfx: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub contentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::ContentInfo>,
            pub macData: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::MacData>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::Pfx>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_ContentInfo_MacData1(contentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::ContentInfo>, macData: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::MacData>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_ContentInfo_MacData1(contentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::ContentInfo>, macData: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::MacData>) = ".ctor";
            inst fn get_AuthSafe() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::ContentInfo>;
            inst fn get_MacData() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::MacData>;
        }
    }
}
