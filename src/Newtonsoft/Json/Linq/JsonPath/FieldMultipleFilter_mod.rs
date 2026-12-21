use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JsonPath+FieldMultipleFilter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq.JsonPath", "FieldMultipleFilter", feature = "Newtonsoft+Json+Linq+JsonPath+FieldMultipleFilter")]
    class FieldMultipleFilter: crate::Newtonsoft::Json::Linq::JsonPath::PathFilter {
        fields {
            pub Names: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            virtual(4) fn ExecuteFilter(root: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, current: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonSelectSettings>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            ctor fn New(names: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>);
            inst fn _ctor(names: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>) = ".ctor";
        }
    }
}
