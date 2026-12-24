use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JsonPath+JPath")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq.JsonPath", "JPath", feature = "Newtonsoft+Json+Linq+JsonPath+JPath")]
    class JPath: __il::Il2CppObject {
        fields {
            pub _expression: __il::Gc<__il::Il2CppString>,
            pub _Filters_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Linq::JsonPath::PathFilter>>>,
            pub _currentIndex: i32,
        }
        methods {
            static fn CreatePathFilter(member: __il::Gc<__il::Il2CppString>, scan: bool) -> __il::Gc<crate::Newtonsoft::Json::Linq::JsonPath::PathFilter>;
            inst fn CreateUnexpectedCharacterException() -> __il::Gc<crate::Newtonsoft::Json::JsonException>;
            inst fn EatWhitespace();
            inst fn EnsureLength(message: __il::Gc<__il::Il2CppString>);
            inst fn Evaluate_JToken_JsonSelectSettings0(root: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, t: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonSelectSettings>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>> = "Evaluate";
            static fn Evaluate_List_1_JToken_JsonSelectSettings1(filters: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Linq::JsonPath::PathFilter>>>, root: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, t: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, settings: __il::Gc<crate::Newtonsoft::Json::Linq::JsonSelectSettings>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Newtonsoft::Json::Linq::JToken>>> = "Evaluate";
            inst fn Match(s: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New(expression: __il::Gc<__il::Il2CppString>);
            inst fn ParseArrayIndexer(indexerCloseChar: __il::Il2CppChar) -> __il::Gc<crate::Newtonsoft::Json::Linq::JsonPath::PathFilter>;
            inst fn ParseExpression() -> __il::Gc<crate::Newtonsoft::Json::Linq::JsonPath::QueryExpression>;
            inst fn ParseIndexer(indexerOpenChar: __il::Il2CppChar, scan: bool) -> __il::Gc<crate::Newtonsoft::Json::Linq::JsonPath::PathFilter>;
            inst fn ParseMain();
            inst fn ParseOperator() -> crate::Newtonsoft::Json::Linq::JsonPath::QueryOperator;
            inst fn ParsePath(filters: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Linq::JsonPath::PathFilter>>>, currentPartStartIndex: i32, query: bool) -> bool;
            inst fn ParseQuery(indexerCloseChar: __il::Il2CppChar, scan: bool) -> __il::Gc<crate::Newtonsoft::Json::Linq::JsonPath::PathFilter>;
            inst fn ParseQuotedField(indexerCloseChar: __il::Il2CppChar, scan: bool) -> __il::Gc<crate::Newtonsoft::Json::Linq::JsonPath::PathFilter>;
            inst fn ParseSide() -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadQuotedString() -> __il::Gc<__il::Il2CppString>;
            inst fn ReadRegexString() -> __il::Gc<__il::Il2CppString>;
            inst fn TryParseExpression(expressionPath: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Linq::JsonPath::PathFilter>>>>) -> bool;
            inst fn TryParseValue(value: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            inst fn _ctor(expression: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Filters() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Linq::JsonPath::PathFilter>>>;
        }
    }
}
