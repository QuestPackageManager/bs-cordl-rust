use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+StringReferenceExtensions")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "StringReferenceExtensions", feature = "Newtonsoft+Json+Utilities+StringReferenceExtensions")]
    class StringReferenceExtensions: __il::Il2CppObject {
        methods {
            static fn EndsWith(s: crate::Newtonsoft::Json::Utilities::StringReference, text: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IndexOf(s: crate::Newtonsoft::Json::Utilities::StringReference, c: __il::Il2CppChar, startIndex: i32, length: i32) -> i32;
            static fn StartsWith(s: crate::Newtonsoft::Json::Utilities::StringReference, text: __il::Gc<__il::Il2CppString>) -> bool;
        }
    }
}
