use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JsonPath+PathFilter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq.JsonPath", "PathFilter", feature = "Newtonsoft+Json+Linq+JsonPath+PathFilter")]
    class PathFilter: __il::Il2CppObject, contract = PathFilter_Methods {
        methods {
            abstract(4) fn ExecuteFilter(root: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, current: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonSelectSettings>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            static fn GetNextScanValue(originalParent: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, container: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, value: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            static fn GetTokenIndex(t: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonSelectSettings>, index: i32) -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
