use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Asn1Set")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "Asn1Set", feature = "Org+BouncyCastle+Asn1+Asn1Set")]
    class Asn1Set: crate::Org::BouncyCastle::Asn1::Asn1Object, contract = Asn1Set_Methods {
        implements {
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub elements: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>>>,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Asn1+Asn1Set+Asn1SetParserImpl")]
            pub Asn1SetParserImpl = crate::Org::BouncyCastle::Asn1::Asn1Set_Asn1SetParserImpl;
            #[cfg(feature = "Org+BouncyCastle+Asn1+Asn1Set+DerComparer")]
            pub DerComparer = crate::Org::BouncyCastle::Asn1::Asn1Set_DerComparer;
        }
        methods {
            virtual(7) fn Asn1Equals(asn1Object: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) -> bool;
            virtual(8) fn Asn1GetHashCode() -> i32;
            virtual(10) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            static fn GetInstance_Asn1TaggedObject__cordl_bool1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set> = "GetInstance";
            static fn GetInstance_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set> = "GetInstance";
            ctor fn New_0();
            ctor fn New_Asn1Encodable1(element: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            ctor fn New_Asn1EncodableVector3(elementVector: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>);
            ctor fn New_Il2CppArray2(elements: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>>>);
            inst fn Sort();
            virtual(13) fn ToArray() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>>>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Asn1Encodable1(element: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn _ctor_Asn1EncodableVector3(elementVector: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>) = ".ctor";
            inst fn _ctor_Il2CppArray2(elements: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>>>) = ".ctor";
            virtual(12) fn get_Count() -> i32;
            virtual(11) fn get_Item(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
            inst fn get_Parser() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SetParser>;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Asn1Set+Asn1SetParserImpl")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "Asn1Set/Asn1SetParserImpl", feature = "Org+BouncyCastle+Asn1+Asn1Set+Asn1SetParserImpl")]
    class Asn1Set_Asn1SetParserImpl: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Asn1::Asn1SetParser,
            crate::Org::BouncyCastle::Asn1::IAsn1Convertible,
        }
        fields {
            pub outer: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
            pub max: i32,
            pub index: i32,
        }
        methods {
            ctor fn New(outer: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>);
            inst fn ReadObject() -> __il::Gc<crate::Org::BouncyCastle::Asn1::IAsn1Convertible>;
            virtual(6) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(outer: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Asn1Set+DerComparer")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "Asn1Set/DerComparer", feature = "Org+BouncyCastle+Asn1+Asn1Set+DerComparer")]
    class Asn1Set_DerComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::IComparer,
        }
        methods {
            inst fn Compare(x: __il::Gc<__il::Il2CppObject>, y: __il::Gc<__il::Il2CppObject>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
