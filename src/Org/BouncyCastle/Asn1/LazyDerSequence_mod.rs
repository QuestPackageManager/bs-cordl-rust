use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+LazyDerSequence")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "LazyDerSequence", feature = "Org+BouncyCastle+Asn1+LazyDerSequence")]
    class LazyDerSequence: crate::Org::BouncyCastle::Asn1::DerSequence {
        fields {
            pub encoded: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(6) fn Encode(derOut: __il::Gc<crate::Org::BouncyCastle::Asn1::DerOutputStream>);
            virtual(10) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New(encoded: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn Parse();
            inst fn _ctor(encoded: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            virtual(13) fn get_Count() -> i32;
            virtual(12) fn get_Item(index: i32) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
        }
    }
}
