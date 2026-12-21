use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonArrayAttribute")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonArrayAttribute", feature = "Newtonsoft+Json+JsonArrayAttribute")]
    class JsonArrayAttribute: crate::Newtonsoft::Json::JsonContainerAttribute {
        fields {
            pub _allowNullItems: bool,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString2(id: __il::Gc<__il::Il2CppString>);
            ctor fn New__cordl_bool1(allowNullItems: bool);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString2(id: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor__cordl_bool1(allowNullItems: bool) = ".ctor";
            inst fn get_AllowNullItems() -> bool;
            inst fn set_AllowNullItems(value: bool);
        }
    }
}
