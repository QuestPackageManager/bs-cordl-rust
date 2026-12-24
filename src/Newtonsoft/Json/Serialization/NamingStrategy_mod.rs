use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+NamingStrategy")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "NamingStrategy", feature = "Newtonsoft+Json+Serialization+NamingStrategy")]
    class NamingStrategy: __il::Il2CppObject, contract = NamingStrategy_Methods {
        fields {
            pub _ProcessDictionaryKeys_k__BackingField: bool,
            pub _ProcessExtensionDataNames_k__BackingField: bool,
            pub _OverrideSpecifiedNames_k__BackingField: bool,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_NamingStrategy1(other: __il::Gc<crate::Newtonsoft::Json::Serialization::NamingStrategy>) -> bool = "Equals";
            virtual(6) fn GetDictionaryKey(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn GetExtensionDataName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(2) fn GetHashCode() -> i32;
            virtual(4) fn GetPropertyName(name: __il::Gc<__il::Il2CppString>, hasSpecifiedName: bool) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            abstract(7) fn ResolvePropertyName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn get_OverrideSpecifiedNames() -> bool;
            inst fn get_ProcessDictionaryKeys() -> bool;
            inst fn get_ProcessExtensionDataNames() -> bool;
            inst fn set_OverrideSpecifiedNames(value: bool);
            inst fn set_ProcessDictionaryKeys(value: bool);
            inst fn set_ProcessExtensionDataNames(value: bool);
        }
    }
}
