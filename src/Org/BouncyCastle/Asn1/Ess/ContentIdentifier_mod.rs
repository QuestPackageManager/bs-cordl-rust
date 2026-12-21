use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Ess+ContentIdentifier")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Ess", "ContentIdentifier", feature = "Org+BouncyCastle+Asn1+Ess+ContentIdentifier")]
    class ContentIdentifier: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
        }
        methods {
            static fn GetInstance(o: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ess::ContentIdentifier>;
            ctor fn New_Asn1OctetString0(value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>);
            ctor fn New_Il2CppArray1(value: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1OctetString0(value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) = ".ctor";
            inst fn _ctor_Il2CppArray1(value: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_Value() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
        }
    }
}
