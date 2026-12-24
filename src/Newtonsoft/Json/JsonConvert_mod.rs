use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonConvert")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonConvert", feature = "Newtonsoft+Json+JsonConvert")]
    class JsonConvert: __il::Il2CppObject {
        methods {
            static fn DeserializeAnonymousType_Il2CppString_T0<T>(value: __il::Gc<__il::Il2CppString>, anonymousTypeObject: T) -> T = "DeserializeAnonymousType";
            static fn DeserializeAnonymousType_JsonSerializerSettings1<T>(value: __il::Gc<__il::Il2CppString>, anonymousTypeObject: T, settings: __il::Gc<crate::Newtonsoft::Json::JsonSerializerSettings>) -> T = "DeserializeAnonymousType";
            static fn DeserializeObject_Il2CppArray4<T>(value: __il::Gc<__il::Il2CppString>, converters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Newtonsoft::Json::JsonConverter>>>) -> T = "DeserializeObject";
            static fn DeserializeObject_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject> = "DeserializeObject";
            static fn DeserializeObject_Il2CppString3<T>(value: __il::Gc<__il::Il2CppString>) -> T = "DeserializeObject";
            static fn DeserializeObject_JsonSerializerSettings1(value: __il::Gc<__il::Il2CppString>, settings: __il::Gc<crate::Newtonsoft::Json::JsonSerializerSettings>) -> __il::Gc<__il::Il2CppObject> = "DeserializeObject";
            static fn DeserializeObject_JsonSerializerSettings5<T>(value: __il::Gc<__il::Il2CppString>, settings: __il::Gc<crate::Newtonsoft::Json::JsonSerializerSettings>) -> T = "DeserializeObject";
            static fn DeserializeObject_Type2(value: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "DeserializeObject";
            static fn DeserializeObject_Type_Il2CppArray6(value: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>, converters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Newtonsoft::Json::JsonConverter>>>) -> __il::Gc<__il::Il2CppObject> = "DeserializeObject";
            static fn DeserializeObject_Type_JsonSerializerSettings7(value: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>, settings: __il::Gc<crate::Newtonsoft::Json::JsonSerializerSettings>) -> __il::Gc<__il::Il2CppObject> = "DeserializeObject";
            static fn DeserializeXNode_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Linq::XDocument> = "DeserializeXNode";
            static fn DeserializeXNode_Il2CppString1(value: __il::Gc<__il::Il2CppString>, deserializeRootElementName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::Linq::XDocument> = "DeserializeXNode";
            static fn DeserializeXNode_Il2CppString__cordl_bool2(value: __il::Gc<__il::Il2CppString>, deserializeRootElementName: __il::Gc<__il::Il2CppString>, writeArrayAttribute: bool) -> __il::Gc<crate::System::Xml::Linq::XDocument> = "DeserializeXNode";
            static fn DeserializeXNode_Il2CppString__cordl_bool__cordl_bool3(value: __il::Gc<__il::Il2CppString>, deserializeRootElementName: __il::Gc<__il::Il2CppString>, writeArrayAttribute: bool, encodeSpecialCharacters: bool) -> __il::Gc<crate::System::Xml::Linq::XDocument> = "DeserializeXNode";
            static fn DeserializeXmlNode_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlDocument> = "DeserializeXmlNode";
            static fn DeserializeXmlNode_Il2CppString1(value: __il::Gc<__il::Il2CppString>, deserializeRootElementName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Xml::XmlDocument> = "DeserializeXmlNode";
            static fn DeserializeXmlNode_Il2CppString__cordl_bool2(value: __il::Gc<__il::Il2CppString>, deserializeRootElementName: __il::Gc<__il::Il2CppString>, writeArrayAttribute: bool) -> __il::Gc<crate::System::Xml::XmlDocument> = "DeserializeXmlNode";
            static fn DeserializeXmlNode_Il2CppString__cordl_bool__cordl_bool3(value: __il::Gc<__il::Il2CppString>, deserializeRootElementName: __il::Gc<__il::Il2CppString>, writeArrayAttribute: bool, encodeSpecialCharacters: bool) -> __il::Gc<crate::System::Xml::XmlDocument> = "DeserializeXmlNode";
            static fn EnsureDecimalPlace_Il2CppString1(text: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "EnsureDecimalPlace";
            static fn EnsureDecimalPlace_f64_Il2CppString0(value: f64, text: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "EnsureDecimalPlace";
            static fn EnsureFloatFormat(value: f64, text: __il::Gc<__il::Il2CppString>, floatFormatHandling: crate::Newtonsoft::Json::FloatFormatHandling, quoteChar: __il::Il2CppChar, nullable: bool) -> __il::Gc<__il::Il2CppString>;
            static fn PopulateObject_Il2CppString_Il2CppObject0(value: __il::Gc<__il::Il2CppString>, target: __il::Gc<__il::Il2CppObject>) = "PopulateObject";
            static fn PopulateObject_JsonSerializerSettings1(value: __il::Gc<__il::Il2CppString>, target: __il::Gc<__il::Il2CppObject>, settings: __il::Gc<crate::Newtonsoft::Json::JsonSerializerSettings>) = "PopulateObject";
            static fn SerializeObjectInternal(value: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>, jsonSerializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> __il::Gc<__il::Il2CppString>;
            static fn SerializeObject_Formatting1(value: __il::Gc<__il::Il2CppObject>, formatting: crate::Newtonsoft::Json::Formatting) -> __il::Gc<__il::Il2CppString> = "SerializeObject";
            static fn SerializeObject_Formatting_Il2CppArray3(value: __il::Gc<__il::Il2CppObject>, formatting: crate::Newtonsoft::Json::Formatting, converters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Newtonsoft::Json::JsonConverter>>>) -> __il::Gc<__il::Il2CppString> = "SerializeObject";
            static fn SerializeObject_Formatting_JsonSerializerSettings6(value: __il::Gc<__il::Il2CppObject>, formatting: crate::Newtonsoft::Json::Formatting, settings: __il::Gc<crate::Newtonsoft::Json::JsonSerializerSettings>) -> __il::Gc<__il::Il2CppString> = "SerializeObject";
            static fn SerializeObject_Il2CppArray2(value: __il::Gc<__il::Il2CppObject>, converters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Newtonsoft::Json::JsonConverter>>>) -> __il::Gc<__il::Il2CppString> = "SerializeObject";
            static fn SerializeObject_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "SerializeObject";
            static fn SerializeObject_JsonSerializerSettings4(value: __il::Gc<__il::Il2CppObject>, settings: __il::Gc<crate::Newtonsoft::Json::JsonSerializerSettings>) -> __il::Gc<__il::Il2CppString> = "SerializeObject";
            static fn SerializeObject_Type_Formatting_JsonSerializerSettings7(value: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>, formatting: crate::Newtonsoft::Json::Formatting, settings: __il::Gc<crate::Newtonsoft::Json::JsonSerializerSettings>) -> __il::Gc<__il::Il2CppString> = "SerializeObject";
            static fn SerializeObject_Type_JsonSerializerSettings5(value: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>, settings: __il::Gc<crate::Newtonsoft::Json::JsonSerializerSettings>) -> __il::Gc<__il::Il2CppString> = "SerializeObject";
            static fn SerializeXNode_Formatting1(node: __il::Gc<crate::System::Xml::Linq::XObject>, formatting: crate::Newtonsoft::Json::Formatting) -> __il::Gc<__il::Il2CppString> = "SerializeXNode";
            static fn SerializeXNode_Formatting__cordl_bool2(node: __il::Gc<crate::System::Xml::Linq::XObject>, formatting: crate::Newtonsoft::Json::Formatting, omitRootObject: bool) -> __il::Gc<__il::Il2CppString> = "SerializeXNode";
            static fn SerializeXNode_XObject0(node: __il::Gc<crate::System::Xml::Linq::XObject>) -> __il::Gc<__il::Il2CppString> = "SerializeXNode";
            static fn SerializeXmlNode_Formatting1(node: __il::Gc<crate::System::Xml::XmlNode>, formatting: crate::Newtonsoft::Json::Formatting) -> __il::Gc<__il::Il2CppString> = "SerializeXmlNode";
            static fn SerializeXmlNode_Formatting__cordl_bool2(node: __il::Gc<crate::System::Xml::XmlNode>, formatting: crate::Newtonsoft::Json::Formatting, omitRootObject: bool) -> __il::Gc<__il::Il2CppString> = "SerializeXmlNode";
            static fn SerializeXmlNode_XmlNode0(node: __il::Gc<crate::System::Xml::XmlNode>) -> __il::Gc<__il::Il2CppString> = "SerializeXmlNode";
            static fn ToStringInternal(value: crate::System::Numerics::BigInteger) -> __il::Gc<__il::Il2CppString>;
            static fn ToString_DateTime0(value: crate::System::DateTime) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_DateTimeOffset2(value: crate::System::DateTimeOffset) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_DateTimeOffset_DateFormatHandling3(value: crate::System::DateTimeOffset, format: crate::Newtonsoft::Json::DateFormatHandling) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_DateTime_DateFormatHandling_DateTimeZoneHandling1(value: crate::System::DateTime, format: crate::Newtonsoft::Json::DateFormatHandling, timeZoneHandling: crate::Newtonsoft::Json::DateTimeZoneHandling) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_Decimal19(value: crate::System::Decimal) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_Enum6(value: __il::Gc<crate::System::Enum>) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_Guid20(value: crate::System::Guid) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_Guid_Il2CppChar21(value: crate::System::Guid, quoteChar: __il::Il2CppChar) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_Il2CppChar5(value: __il::Il2CppChar) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_Il2CppObject29(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_Il2CppString26(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_Il2CppString_Il2CppChar27(value: __il::Gc<__il::Il2CppString>, delimiter: __il::Il2CppChar) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_Il2CppString_Il2CppChar_StringEscapeHandling28(value: __il::Gc<__il::Il2CppString>, delimiter: __il::Il2CppChar, stringEscapeHandling: crate::Newtonsoft::Json::StringEscapeHandling) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_TimeSpan22(value: crate::System::TimeSpan) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_TimeSpan_Il2CppChar23(value: crate::System::TimeSpan, quoteChar: __il::Il2CppChar) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_Uri24(value: __il::Gc<crate::System::Uri>) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_Uri_Il2CppChar25(value: __il::Gc<crate::System::Uri>, quoteChar: __il::Il2CppChar) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString__cordl_bool4(value: bool) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_f32_13(value: f32) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_f32_FloatFormatHandling_Il2CppChar__cordl_bool14(value: f32, floatFormatHandling: crate::Newtonsoft::Json::FloatFormatHandling, quoteChar: __il::Il2CppChar, nullable: bool) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_f64_15(value: f64) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_f64_FloatFormatHandling_Il2CppChar__cordl_bool16(value: f64, floatFormatHandling: crate::Newtonsoft::Json::FloatFormatHandling, quoteChar: __il::Il2CppChar, nullable: bool) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_i16_8(value: i16) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_i32_7(value: i32) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_i64_11(value: i64) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_i8_18(value: i8) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_u16_9(value: u16) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_u32_10(value: u32) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_u64_12(value: u64) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn ToString_u8_17(value: u8) -> __il::Gc<__il::Il2CppString> = "ToString";
            static fn get_DefaultSettings() -> __il::Gc<crate::System::Func_1<__il::Gc<crate::Newtonsoft::Json::JsonSerializerSettings>>>;
            static fn set_DefaultSettings(value: __il::Gc<crate::System::Func_1<__il::Gc<crate::Newtonsoft::Json::JsonSerializerSettings>>>);
        }
    }
}
