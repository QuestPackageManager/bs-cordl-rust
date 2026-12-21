use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JsonPath+FieldFilter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq.JsonPath", "FieldFilter", feature = "Newtonsoft+Json+Linq+JsonPath+FieldFilter")]
    class FieldFilter: crate::Newtonsoft::Json::Linq::JsonPath::PathFilter {
        fields {
            pub Name: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(4) fn ExecuteFilter(root: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, current: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonSelectSettings>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            ctor fn New(name: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
