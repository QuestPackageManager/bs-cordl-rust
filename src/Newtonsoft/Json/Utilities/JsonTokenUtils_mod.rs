use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+JsonTokenUtils")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "JsonTokenUtils", feature = "Newtonsoft+Json+Utilities+JsonTokenUtils")]
    class JsonTokenUtils: __il::Il2CppObject {
        methods {
            static fn IsEndToken(token: crate::Newtonsoft::Json::JsonToken) -> bool;
            static fn IsPrimitiveToken(token: crate::Newtonsoft::Json::JsonToken) -> bool;
            static fn IsStartToken(token: crate::Newtonsoft::Json::JsonToken) -> bool;
        }
    }
}
