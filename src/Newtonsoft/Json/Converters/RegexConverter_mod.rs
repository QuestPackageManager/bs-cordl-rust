use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+RegexConverter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "RegexConverter", feature = "Newtonsoft+Json+Converters+RegexConverter")]
    class RegexConverter: crate::Newtonsoft::Json::JsonConverter {
        consts {
            OptionsName: &'static str = "Options";
            PatternName: &'static str = "Pattern";
        }
        methods {
            virtual(6) fn CanConvert(objectType: __il::Gc<crate::System::Type>) -> bool;
            inst fn HasFlag(options: crate::System::Text::RegularExpressions::RegexOptions, flag: crate::System::Text::RegularExpressions::RegexOptions) -> bool;
            inst fn IsRegex(objectType: __il::Gc<crate::System::Type>) -> bool;
            ctor fn New();
            virtual(5) fn ReadJson(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, existingValue: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadRegexObject(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> __il::Gc<crate::System::Text::RegularExpressions::Regex>;
            inst fn ReadRegexString(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>) -> __il::Gc<__il::Il2CppObject>;
            inst fn WriteBson(writer: __il::Gc<crate::Newtonsoft::Json::Bson::BsonWriter>, regex: __il::Gc<crate::System::Text::RegularExpressions::Regex>);
            virtual(4) fn WriteJson_Il2CppObject0(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, value: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) = "WriteJson";
            inst fn WriteJson_Regex1(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, regex: __il::Gc<crate::System::Text::RegularExpressions::Regex>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) = "WriteJson";
            inst fn _ctor() = ".ctor";
        }
    }
}
