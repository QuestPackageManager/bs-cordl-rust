use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+PkiFreeText")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "PkiFreeText", feature = "Org+BouncyCastle+Asn1+Cmp+PkiFreeText")]
    class PkiFreeText: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub strings: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiFreeText> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiFreeText> = "GetInstance";
            inst fn GetStringAt(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtf8String>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerUtf8String1(p: __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtf8String>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerUtf8String1(p: __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtf8String>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtf8String>;
            inst fn get_Size() -> i32;
        }
    }
}
