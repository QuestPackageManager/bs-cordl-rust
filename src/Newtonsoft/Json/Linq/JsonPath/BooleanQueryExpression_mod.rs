use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JsonPath+BooleanQueryExpression")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq.JsonPath", "BooleanQueryExpression", feature = "Newtonsoft+Json+Linq+JsonPath+BooleanQueryExpression")]
    class BooleanQueryExpression: crate::Newtonsoft::Json::Linq::JsonPath::QueryExpression {
        fields {
            pub Left: __il::Gc<__il::Il2CppObject>,
            pub Right: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            static fn EqualsWithStrictMatch(value: __il::Gc<crate::Newtonsoft::Json::Linq::JValue>, queryValue: __il::Gc<crate::Newtonsoft::Json::Linq::JValue>) -> bool;
            static fn EqualsWithStringCoercion(value: __il::Gc<crate::Newtonsoft::Json::Linq::JValue>, queryValue: __il::Gc<crate::Newtonsoft::Json::Linq::JValue>) -> bool;
            inst fn GetResult(root: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, t: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, o: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>>;
            virtual(4) fn IsMatch(root: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, t: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonSelectSettings>) -> bool;
            inst fn MatchTokens(leftResult: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, rightResult: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonSelectSettings>) -> bool;
            ctor fn New(_cordl_operator: crate::Newtonsoft::Json::Linq::JsonPath::QueryOperator, left: __il::Gc<__il::Il2CppObject>, right: __il::Gc<__il::Il2CppObject>);
            static fn RegexEquals(input: __il::Gc<crate::Newtonsoft::Json::Linq::JValue>, pattern: __il::Gc<crate::Newtonsoft::Json::Linq::JValue>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonSelectSettings>) -> bool;
            inst fn _ctor(_cordl_operator: crate::Newtonsoft::Json::Linq::JsonPath::QueryOperator, left: __il::Gc<__il::Il2CppObject>, right: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
