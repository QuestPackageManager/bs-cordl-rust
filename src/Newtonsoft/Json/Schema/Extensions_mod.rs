use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Schema+Extensions")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Schema", "Extensions", feature = "Newtonsoft+Json+Schema+Extensions")]
    class Extensions: __il::Il2CppObject {
        methods {
            static fn IsValid_ByRefMut1(source: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>, errorMessages: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<__il::Il2CppString>>>>) -> bool = "IsValid";
            static fn IsValid_JToken_JsonSchema0(source: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>) -> bool = "IsValid";
            static fn Validate_JToken_JsonSchema0(source: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>) = "Validate";
            static fn Validate_ValidationEventHandler1(source: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>, schema: __il::Gc<crate::Newtonsoft::Json::Schema::JsonSchema>, validationEventHandler: __il::Gc<crate::Newtonsoft::Json::Schema::ValidationEventHandler>) = "Validate";
        }
    }
}
