use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JsonPath+CompositeExpression")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq.JsonPath", "CompositeExpression", feature = "Newtonsoft+Json+Linq+JsonPath+CompositeExpression")]
    class CompositeExpression: crate::Newtonsoft::Json::Linq::JsonPath::QueryExpression {
        fields {
            pub _Expressions_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Linq::JsonPath::QueryExpression>>>,
        }
        methods {
            virtual(4) fn IsMatch(root: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, t: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonSelectSettings>) -> bool;
            ctor fn New(_cordl_operator: crate::Newtonsoft::Json::Linq::JsonPath::QueryOperator);
            inst fn _ctor(_cordl_operator: crate::Newtonsoft::Json::Linq::JsonPath::QueryOperator) = ".ctor";
            inst fn get_Expressions() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Linq::JsonPath::QueryExpression>>>;
            inst fn set_Expressions(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Linq::JsonPath::QueryExpression>>>);
        }
    }
}
