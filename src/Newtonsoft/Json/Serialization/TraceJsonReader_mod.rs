use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+TraceJsonReader")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "TraceJsonReader", feature = "Newtonsoft+Json+Serialization+TraceJsonReader")]
    class TraceJsonReader: crate::Newtonsoft::Json::JsonReader {
        implements {
            crate::Newtonsoft::Json::IJsonLineInfo,
        }
        fields {
            pub _innerReader: __il::Gc<crate::Newtonsoft::Json::JsonReader>,
            pub _textWriter: __il::Gc<crate::Newtonsoft::Json::JsonTextWriter>,
            pub _sw: __il::Gc<crate::System::IO::StringWriter>,
        }
        methods {
            virtual(31) fn Close();
            inst fn GetDeserializedJsonMessage() -> __il::Gc<__il::Il2CppString>;
            ctor fn New(innerReader: __il::Gc<crate::Newtonsoft::Json::JsonReader>);
            inst fn Newtonsoft_Json_IJsonLineInfo_HasLineInfo() -> bool = "Newtonsoft.Json.IJsonLineInfo.HasLineInfo";
            inst fn Newtonsoft_Json_IJsonLineInfo_get_LineNumber() -> i32 = "Newtonsoft.Json.IJsonLineInfo.get_LineNumber";
            inst fn Newtonsoft_Json_IJsonLineInfo_get_LinePosition() -> i32 = "Newtonsoft.Json.IJsonLineInfo.get_LinePosition";
            virtual(21) fn Read() -> bool;
            virtual(26) fn ReadAsBoolean() -> crate::System::Nullable_1<bool>;
            virtual(24) fn ReadAsBytes() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(28) fn ReadAsDateTime() -> crate::System::Nullable_1<crate::System::DateTime>;
            virtual(29) fn ReadAsDateTimeOffset() -> crate::System::Nullable_1<crate::System::DateTimeOffset>;
            virtual(27) fn ReadAsDecimal() -> crate::System::Nullable_1<crate::System::Decimal>;
            virtual(25) fn ReadAsDouble() -> crate::System::Nullable_1<f64>;
            virtual(22) fn ReadAsInt32() -> crate::System::Nullable_1<i32>;
            virtual(23) fn ReadAsString() -> __il::Gc<__il::Il2CppString>;
            inst fn WriteCurrentToken();
            inst fn _ctor(innerReader: __il::Gc<crate::Newtonsoft::Json::JsonReader>) = ".ctor";
            virtual(19) fn get_Depth() -> i32;
            virtual(20) fn get_Path() -> __il::Gc<__il::Il2CppString>;
            virtual(14) fn get_QuoteChar() -> __il::Il2CppChar;
            virtual(16) fn get_TokenType() -> crate::Newtonsoft::Json::JsonToken;
            virtual(17) fn get_Value() -> __il::Gc<__il::Il2CppObject>;
            virtual(18) fn get_ValueType() -> __il::Gc<crate::System::Type>;
            virtual(15) fn set_QuoteChar(value: __il::Il2CppChar);
        }
    }
}
