use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+ASN1")]
cordl_type! {
    #[il2cpp("Mono.Security", "ASN1", feature = "Mono+Security+ASN1")]
    class ASN1: __il::Il2CppObject {
        fields {
            pub m_nTag: u8,
            pub m_aValue: __il::Gc<__il::Il2CppArray<u8>>,
            pub elist: __il::Gc<crate::System::Collections::ArrayList>,
        }
        methods {
            inst fn Add(asn1: __il::Gc<crate::Mono::Security::ASN1>) -> __il::Gc<crate::Mono::Security::ASN1>;
            inst fn Decode(asn1: __il::Gc<__il::Il2CppArray<u8>>, anPos: __il::ByRefMut<i32>, anLength: i32);
            inst fn DecodeTLV(asn1: __il::Gc<__il::Il2CppArray<u8>>, pos: __il::ByRefMut<i32>, tag: __il::ByRefMut<u8>, length: __il::ByRefMut<i32>, content: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>);
            virtual(4) fn GetBytes() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_Il2CppArray2(data: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_u8_0(tag: u8);
            ctor fn New_u8_Il2CppArray1(tag: u8, data: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Il2CppArray2(data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_u8_0(tag: u8) = ".ctor";
            inst fn _ctor_u8_Il2CppArray1(tag: u8, data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Value() -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
