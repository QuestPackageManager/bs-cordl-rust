use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+DictionaryEntry")]
cordl_type! {
    #[il2cpp("System.Collections", "DictionaryEntry", feature = "System+Collections+DictionaryEntry")]
    struct DictionaryEntry {
        fields {
            pub _key: __il::Gc<__il::Il2CppObject>,
            pub _value: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn _ctor(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_Key() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
