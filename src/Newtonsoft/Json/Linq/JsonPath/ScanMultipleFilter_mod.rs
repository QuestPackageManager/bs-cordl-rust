use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JsonPath+ScanMultipleFilter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq.JsonPath", "ScanMultipleFilter", feature = "Newtonsoft+Json+Linq+JsonPath+ScanMultipleFilter")]
    class ScanMultipleFilter: crate::Newtonsoft::Json::Linq::JsonPath::PathFilter {
        fields {
            pub _names: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            virtual(4) fn ExecuteFilter(root: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, current: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonSelectSettings>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            ctor fn New(names: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>);
            inst fn _ctor(names: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>) = ".ctor";
        }
    }
}
