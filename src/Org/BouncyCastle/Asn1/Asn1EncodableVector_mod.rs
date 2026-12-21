use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Asn1EncodableVector")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "Asn1EncodableVector", feature = "Org+BouncyCastle+Asn1+Asn1EncodableVector")]
    class Asn1EncodableVector: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub elements: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>>>,
            pub elementCount: i32,
            pub copyOnWrite: bool,
        }
        consts {
            DefaultCapacity: i32 = 10i32;
        }
        methods {
            inst fn AddAll(other: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>);
            inst fn AddOptional(objs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>>>);
            inst fn AddOptionalTagged(isExplicit: bool, tagNo: i32, obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            inst fn Add_Asn1Encodable0(element: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = "Add";
            inst fn Add_Il2CppArray1(objs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>>>) = "Add";
            static fn CloneElements(elements: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>>>;
            inst fn CopyElements() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>>>;
            static fn FromEnumerable(e: __il::Gc<crate::System::Collections::IEnumerable>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New_0();
            ctor fn New_Il2CppArray2(v: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>>>);
            ctor fn New_i32_1(initialCapacity: i32);
            inst fn Reallocate(minCapacity: i32);
            inst fn TakeElements() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>>>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppArray2(v: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>>>) = ".ctor";
            inst fn _ctor_i32_1(initialCapacity: i32) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
        }
    }
}
