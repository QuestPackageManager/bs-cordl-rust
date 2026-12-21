use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JTokenReader")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq", "JTokenReader", feature = "Newtonsoft+Json+Linq+JTokenReader")]
    class JTokenReader: crate::Newtonsoft::Json::JsonReader {
        implements {
            crate::Newtonsoft::Json::IJsonLineInfo,
        }
        fields {
            pub _root: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>,
            pub _initialPath: __il::Gc<__il::Il2CppString>,
            pub _parent: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>,
            pub _current: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>,
        }
        methods {
            inst fn GetEndToken(c: __il::Gc<crate::Newtonsoft::Json::Linq::JContainer>) -> crate::System::Nullable_1<crate::Newtonsoft::Json::JsonToken>;
            ctor fn New_Il2CppString1(token: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, initialPath: __il::Gc<__il::Il2CppString>);
            ctor fn New_JToken0(token: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            inst fn Newtonsoft_Json_IJsonLineInfo_HasLineInfo() -> bool = "Newtonsoft.Json.IJsonLineInfo.HasLineInfo";
            inst fn Newtonsoft_Json_IJsonLineInfo_get_LineNumber() -> i32 = "Newtonsoft.Json.IJsonLineInfo.get_LineNumber";
            inst fn Newtonsoft_Json_IJsonLineInfo_get_LinePosition() -> i32 = "Newtonsoft.Json.IJsonLineInfo.get_LinePosition";
            virtual(21) fn Read() -> bool;
            inst fn ReadInto(c: __il::Gc<crate::Newtonsoft::Json::Linq::JContainer>) -> bool;
            inst fn ReadOver(t: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) -> bool;
            inst fn ReadToEnd() -> bool;
            inst fn SafeToString(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            inst fn SetEnd(c: __il::Gc<crate::Newtonsoft::Json::Linq::JContainer>) -> bool;
            inst fn SetToken(token: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>);
            inst fn _ctor_Il2CppString1(token: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, initialPath: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_JToken0(token: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>) = ".ctor";
            inst fn get_CurrentToken() -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            virtual(20) fn get_Path() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
