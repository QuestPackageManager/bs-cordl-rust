use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+TraceJsonWriter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "TraceJsonWriter", feature = "Newtonsoft+Json+Serialization+TraceJsonWriter")]
    class TraceJsonWriter: crate::Newtonsoft::Json::JsonWriter {
        fields {
            pub _innerWriter: __il::Gc<crate::Newtonsoft::Json::JsonWriter>,
            pub _textWriter: __il::Gc<crate::Newtonsoft::Json::JsonTextWriter>,
            pub _sw: __il::Gc<crate::System::IO::StringWriter>,
        }
        methods {
            virtual(67) fn Close();
            virtual(66) fn Flush();
            inst fn GetSerializedJsonMessage() -> __il::Gc<__il::Il2CppString>;
            ctor fn New(innerWriter: __il::Gc<crate::Newtonsoft::Json::JsonWriter>);
            virtual(124) fn WriteComment(text: __il::Gc<__il::Il2CppString>);
            virtual(71) fn WriteEndArray();
            virtual(73) fn WriteEndConstructor();
            virtual(69) fn WriteEndObject();
            virtual(82) fn WriteNull();
            virtual(74) fn WritePropertyName_Il2CppString0(name: __il::Gc<__il::Il2CppString>) = "WritePropertyName";
            virtual(75) fn WritePropertyName__cordl_bool1(name: __il::Gc<__il::Il2CppString>, escape: bool) = "WritePropertyName";
            virtual(84) fn WriteRaw(json: __il::Gc<__il::Il2CppString>);
            virtual(85) fn WriteRawValue(json: __il::Gc<__il::Il2CppString>);
            virtual(70) fn WriteStartArray();
            virtual(72) fn WriteStartConstructor(name: __il::Gc<__il::Il2CppString>);
            virtual(68) fn WriteStartObject();
            virtual(83) fn WriteUndefined();
            virtual(100) fn WriteValue_DateTime9(value: crate::System::DateTime) = "WriteValue";
            virtual(101) fn WriteValue_DateTimeOffset11(value: crate::System::DateTimeOffset) = "WriteValue";
            virtual(99) fn WriteValue_Decimal0(value: crate::System::Decimal) = "WriteValue";
            virtual(102) fn WriteValue_Guid17(value: crate::System::Guid) = "WriteValue";
            virtual(121) fn WriteValue_Il2CppArray8(value: __il::Gc<__il::Il2CppArray<u8>>) = "WriteValue";
            virtual(96) fn WriteValue_Il2CppChar6(value: __il::Il2CppChar) = "WriteValue";
            virtual(123) fn WriteValue_Il2CppObject23(value: __il::Gc<__il::Il2CppObject>) = "WriteValue";
            virtual(86) fn WriteValue_Il2CppString28(value: __il::Gc<__il::Il2CppString>) = "WriteValue";
            virtual(116) fn WriteValue_Nullable_1_1(value: crate::System::Nullable_1<crate::System::Decimal>) = "WriteValue";
            virtual(117) fn WriteValue_Nullable_1_10(value: crate::System::Nullable_1<crate::System::DateTime>) = "WriteValue";
            virtual(118) fn WriteValue_Nullable_1_12(value: crate::System::Nullable_1<crate::System::DateTimeOffset>) = "WriteValue";
            virtual(109) fn WriteValue_Nullable_1_14(value: crate::System::Nullable_1<f64>) = "WriteValue";
            virtual(108) fn WriteValue_Nullable_1_16(value: crate::System::Nullable_1<f32>) = "WriteValue";
            virtual(119) fn WriteValue_Nullable_1_18(value: crate::System::Nullable_1<crate::System::Guid>) = "WriteValue";
            virtual(104) fn WriteValue_Nullable_1_20(value: crate::System::Nullable_1<i32>) = "WriteValue";
            virtual(106) fn WriteValue_Nullable_1_22(value: crate::System::Nullable_1<i64>) = "WriteValue";
            virtual(115) fn WriteValue_Nullable_1_25(value: crate::System::Nullable_1<i8>) = "WriteValue";
            virtual(111) fn WriteValue_Nullable_1_27(value: crate::System::Nullable_1<i16>) = "WriteValue";
            virtual(110) fn WriteValue_Nullable_1_3(value: crate::System::Nullable_1<bool>) = "WriteValue";
            virtual(120) fn WriteValue_Nullable_1_30(value: crate::System::Nullable_1<crate::System::TimeSpan>) = "WriteValue";
            virtual(105) fn WriteValue_Nullable_1_32(value: crate::System::Nullable_1<u32>) = "WriteValue";
            virtual(107) fn WriteValue_Nullable_1_34(value: crate::System::Nullable_1<u64>) = "WriteValue";
            virtual(112) fn WriteValue_Nullable_1_37(value: crate::System::Nullable_1<u16>) = "WriteValue";
            virtual(114) fn WriteValue_Nullable_1_5(value: crate::System::Nullable_1<u8>) = "WriteValue";
            virtual(113) fn WriteValue_Nullable_1_7(value: crate::System::Nullable_1<__il::Il2CppChar>) = "WriteValue";
            virtual(103) fn WriteValue_TimeSpan29(value: crate::System::TimeSpan) = "WriteValue";
            virtual(122) fn WriteValue_Uri35(value: __il::Gc<crate::System::Uri>) = "WriteValue";
            virtual(93) fn WriteValue__cordl_bool2(value: bool) = "WriteValue";
            virtual(91) fn WriteValue_f32_15(value: f32) = "WriteValue";
            virtual(92) fn WriteValue_f64_13(value: f64) = "WriteValue";
            virtual(94) fn WriteValue_i16_26(value: i16) = "WriteValue";
            virtual(87) fn WriteValue_i32_19(value: i32) = "WriteValue";
            virtual(89) fn WriteValue_i64_21(value: i64) = "WriteValue";
            virtual(98) fn WriteValue_i8_24(value: i8) = "WriteValue";
            virtual(95) fn WriteValue_u16_36(value: u16) = "WriteValue";
            virtual(88) fn WriteValue_u32_31(value: u32) = "WriteValue";
            virtual(90) fn WriteValue_u64_33(value: u64) = "WriteValue";
            virtual(97) fn WriteValue_u8_4(value: u8) = "WriteValue";
            virtual(125) fn WriteWhitespace(ws: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(innerWriter: __il::Gc<crate::Newtonsoft::Json::JsonWriter>) = ".ctor";
        }
    }
}
