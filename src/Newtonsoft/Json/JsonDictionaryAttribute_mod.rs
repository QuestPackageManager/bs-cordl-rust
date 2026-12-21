use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonDictionaryAttribute")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonDictionaryAttribute", feature = "Newtonsoft+Json+JsonDictionaryAttribute")]
    class JsonDictionaryAttribute: crate::Newtonsoft::Json::JsonContainerAttribute {
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(id: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(id: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
