use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+StringReference")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "StringReference", feature = "Newtonsoft+Json+Utilities+StringReference")]
    struct StringReference {
        fields {
            pub _chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub _startIndex: i32,
            pub _length: i32,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startIndex: i32, length: i32) = ".ctor";
            inst fn get_Chars() -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>;
            inst fn get_Item(i: i32) -> __il::Il2CppChar;
            inst fn get_Length() -> i32;
            inst fn get_StartIndex() -> i32;
        }
    }
}
