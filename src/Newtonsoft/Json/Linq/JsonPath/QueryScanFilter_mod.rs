use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JsonPath+QueryScanFilter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq.JsonPath", "QueryScanFilter", feature = "Newtonsoft+Json+Linq+JsonPath+QueryScanFilter")]
    class QueryScanFilter: crate::Newtonsoft::Json::Linq::JsonPath::PathFilter {
        fields {
            pub Expression: __il::Gc<crate::Newtonsoft::Json::Linq::JsonPath::QueryExpression>,
        }
        methods {
            virtual(4) fn ExecuteFilter(root: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, current: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonSelectSettings>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            ctor fn New(expression: __il::Gc<crate::Newtonsoft::Json::Linq::JsonPath::QueryExpression>);
            inst fn _ctor(expression: __il::Gc<crate::Newtonsoft::Json::Linq::JsonPath::QueryExpression>) = ".ctor";
        }
    }
}
