use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JsonPath+QueryExpression")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq.JsonPath", "QueryExpression", feature = "Newtonsoft+Json+Linq+JsonPath+QueryExpression")]
    class QueryExpression: __il::Il2CppObject, contract = QueryExpression_Methods {
        fields {
            pub Operator: crate::Newtonsoft::Json::Linq::JsonPath::QueryOperator,
        }
        methods {
            inst fn IsMatch_JToken_JToken0(root: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, t: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> bool = "IsMatch";
            abstract(4) fn IsMatch_JsonSelectSettings1(root: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, t: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonSelectSettings>) -> bool = "IsMatch";
            ctor fn New(_cordl_operator: crate::Newtonsoft::Json::Linq::JsonPath::QueryOperator);
            inst fn _ctor(_cordl_operator: crate::Newtonsoft::Json::Linq::JsonPath::QueryOperator) = ".ctor";
        }
    }
}
