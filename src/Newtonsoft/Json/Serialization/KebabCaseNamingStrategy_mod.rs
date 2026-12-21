use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+KebabCaseNamingStrategy")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "KebabCaseNamingStrategy", feature = "Newtonsoft+Json+Serialization+KebabCaseNamingStrategy")]
    class KebabCaseNamingStrategy: crate::Newtonsoft::Json::Serialization::NamingStrategy {
        methods {
            ctor fn New_2();
            ctor fn New__cordl_bool__cordl_bool0(processDictionaryKeys: bool, overrideSpecifiedNames: bool);
            ctor fn New__cordl_bool__cordl_bool__cordl_bool1(processDictionaryKeys: bool, overrideSpecifiedNames: bool, processExtensionDataNames: bool);
            virtual(7) fn ResolvePropertyName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_2() = ".ctor";
            inst fn _ctor__cordl_bool__cordl_bool0(processDictionaryKeys: bool, overrideSpecifiedNames: bool) = ".ctor";
            inst fn _ctor__cordl_bool__cordl_bool__cordl_bool1(processDictionaryKeys: bool, overrideSpecifiedNames: bool, processExtensionDataNames: bool) = ".ctor";
        }
    }
}
