use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+DefaultNamingStrategy")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "DefaultNamingStrategy", feature = "Newtonsoft+Json+Serialization+DefaultNamingStrategy")]
    class DefaultNamingStrategy: crate::Newtonsoft::Json::Serialization::NamingStrategy {
        methods {
            ctor fn New();
            virtual(7) fn ResolvePropertyName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
