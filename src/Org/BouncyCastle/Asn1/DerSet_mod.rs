use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+DerSet")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "DerSet", feature = "Org+BouncyCastle+Asn1+DerSet")]
    class DerSet: crate::Org::BouncyCastle::Asn1::Asn1Set {
        methods {
            virtual(6) fn Encode(derOut: __il::Gc<crate::Org::BouncyCastle::Asn1::DerOutputStream>);
            static fn FromVector_Asn1EncodableVector0(elementVector: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerSet> = "FromVector";
            static fn FromVector__cordl_bool1(elementVector: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>, needsSorting: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerSet> = "FromVector";
            ctor fn New_0();
            ctor fn New_Asn1Encodable1(element: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            ctor fn New_Asn1EncodableVector3(elementVector: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>);
            ctor fn New_Asn1EncodableVector__cordl_bool4(elementVector: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>, needsSorting: bool);
            ctor fn New_Il2CppArray2(elements: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>>>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Asn1Encodable1(element: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn _ctor_Asn1EncodableVector3(elementVector: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>) = ".ctor";
            inst fn _ctor_Asn1EncodableVector__cordl_bool4(elementVector: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>, needsSorting: bool) = ".ctor";
            inst fn _ctor_Il2CppArray2(elements: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>>>) = ".ctor";
        }
    }
}
