use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Pkcs+SafeBag")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Pkcs", "SafeBag", feature = "Org+BouncyCastle+Asn1+Pkcs+SafeBag")]
    class SafeBag: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub bagID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub bagValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>,
            pub bagAttributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::SafeBag>;
            ctor fn New_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerObjectIdentifier_Asn1Object0(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>);
            ctor fn New_DerObjectIdentifier_Asn1Object_Asn1Set1(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>, bagAttributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_Asn1Object0(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_Asn1Object_Asn1Set1(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>, bagAttributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>) = ".ctor";
            inst fn get_BagAttributes() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>;
            inst fn get_BagID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn get_BagValue() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
        }
    }
}
