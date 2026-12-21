use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Android+AndroidLocale")]
cordl_type! {
    #[il2cpp("UnityEngine.Android", "AndroidLocale", feature = "UnityEngine+Android+AndroidLocale")]
    class AndroidLocale: __il::Il2CppObject {
        fields {
            pub _country_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _language_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(_country: __il::Gc<__il::Il2CppString>, _language: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(_country: __il::Gc<__il::Il2CppString>, _language: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_country() -> __il::Gc<__il::Il2CppString>;
            inst fn get_language() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
