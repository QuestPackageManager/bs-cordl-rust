use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+KekIdentifier")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "KekIdentifier", feature = "Org+BouncyCastle+Asn1+Cms+KekIdentifier")]
    class KekIdentifier: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub keyIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
            pub date: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>,
            pub other: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OtherKeyAttribute>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KekIdentifier> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KekIdentifier> = "GetInstance";
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Il2CppArray_DerGeneralizedTime_OtherKeyAttribute0(keyIdentifier: __il::Gc<__il::Il2CppArray<u8>>, date: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>, other: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OtherKeyAttribute>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Il2CppArray_DerGeneralizedTime_OtherKeyAttribute0(keyIdentifier: __il::Gc<__il::Il2CppArray<u8>>, date: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>, other: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OtherKeyAttribute>) = ".ctor";
            inst fn get_Date() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>;
            inst fn get_KeyIdentifier() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
            inst fn get_Other() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OtherKeyAttribute>;
        }
    }
}
