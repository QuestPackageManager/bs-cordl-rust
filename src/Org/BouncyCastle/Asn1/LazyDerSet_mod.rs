use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+LazyDerSet")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "LazyDerSet", feature = "Org+BouncyCastle+Asn1+LazyDerSet")]
    class LazyDerSet: crate::Org::BouncyCastle::Asn1::DerSet {
        fields {
            pub encoded: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(6) fn Encode(derOut: __il::Gc<crate::Org::BouncyCastle::Asn1::DerOutputStream>);
            virtual(10) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New(encoded: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn Parse();
            inst fn _ctor(encoded: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            virtual(12) fn get_Count() -> i32;
            virtual(11) fn get_Item(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
        }
    }
}
