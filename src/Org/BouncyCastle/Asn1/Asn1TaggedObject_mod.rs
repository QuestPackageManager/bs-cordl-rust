use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Asn1TaggedObject")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "Asn1TaggedObject", feature = "Org+BouncyCastle+Asn1+Asn1TaggedObject")]
    class Asn1TaggedObject: crate::Org::BouncyCastle::Asn1::Asn1Object, contract = Asn1TaggedObject_Methods {
        implements {
            crate::Org::BouncyCastle::Asn1::Asn1TaggedObjectParser,
            crate::Org::BouncyCastle::Asn1::IAsn1Convertible,
        }
        fields {
            pub tagNo: i32,
            pub explicitly: bool,
            pub obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>,
        }
        methods {
            virtual(7) fn Asn1Equals(asn1Object: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) -> bool;
            virtual(8) fn Asn1GetHashCode() -> i32;
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject> = "GetInstance";
            inst fn GetObject() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn GetObjectParser(tag: i32, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::IAsn1Convertible>;
            static fn IsConstructed(isExplicit: bool, obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) -> bool;
            inst fn IsEmpty() -> bool;
            inst fn IsExplicit() -> bool;
            ctor fn New__cordl_bool_i32_Asn1Encodable1(explicitly: bool, tagNo: i32, obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            ctor fn New_i32_Asn1Encodable0(tagNo: i32, obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor__cordl_bool_i32_Asn1Encodable1(explicitly: bool, tagNo: i32, obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn _ctor_i32_Asn1Encodable0(tagNo: i32, obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn get_TagNo() -> i32;
        }
    }
}
