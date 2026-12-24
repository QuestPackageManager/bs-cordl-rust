use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Linq+JTokenWriter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Linq", "JTokenWriter", feature = "Newtonsoft+Json+Linq+JTokenWriter")]
    class JTokenWriter: crate::Newtonsoft::Json::JsonWriter {
        fields {
            pub _token: __il::Gc<crate::Newtonsoft::Json::Linq::JContainer>,
            pub _parent: __il::Gc<crate::Newtonsoft::Json::Linq::JContainer>,
            pub _value: __il::Gc<crate::Newtonsoft::Json::Linq::JValue>,
            pub _current: __il::Gc<crate::Newtonsoft::Json::Linq::JToken>,
        }
        methods {
            inst fn AddJValue(value: __il::Gc<crate::Newtonsoft::Json::Linq::JValue>, token: crate::Newtonsoft::Json::JsonToken);
            inst fn AddParent(container: __il::Gc<crate::Newtonsoft::Json::Linq::JContainer>);
            inst fn AddRawValue(value: __il::Gc<__il::Il2CppObject>, _cordl_type: crate::Newtonsoft::Json::Linq::JTokenType, token: crate::Newtonsoft::Json::JsonToken);
            virtual(67) fn Close();
            virtual(66) fn Flush();
            ctor fn New_1();
            ctor fn New_JContainer0(container: __il::Gc<crate::Newtonsoft::Json::Linq::JContainer>);
            inst fn RemoveParent();
            virtual(124) fn WriteComment(text: __il::Gc<__il::Il2CppString>);
            virtual(78) fn WriteEnd(token: crate::Newtonsoft::Json::JsonToken);
            virtual(82) fn WriteNull();
            virtual(74) fn WritePropertyName(name: __il::Gc<__il::Il2CppString>);
            virtual(84) fn WriteRaw(json: __il::Gc<__il::Il2CppString>);
            virtual(70) fn WriteStartArray();
            virtual(72) fn WriteStartConstructor(name: __il::Gc<__il::Il2CppString>);
            virtual(68) fn WriteStartObject();
            virtual(77) fn WriteToken(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, writeChildren: bool, writeDateConstructorAsDate: bool, writeComments: bool);
            virtual(24) fn WriteTokenAsync(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, writeChildren: bool, writeDateConstructorAsDate: bool, writeComments: bool, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(83) fn WriteUndefined();
            virtual(100) fn WriteValue_DateTime15(value: crate::System::DateTime) = "WriteValue";
            virtual(101) fn WriteValue_DateTimeOffset16(value: crate::System::DateTimeOffset) = "WriteValue";
            virtual(99) fn WriteValue_Decimal14(value: crate::System::Decimal) = "WriteValue";
            virtual(102) fn WriteValue_Guid19(value: crate::System::Guid) = "WriteValue";
            virtual(121) fn WriteValue_Il2CppArray17(value: __il::Gc<__il::Il2CppArray<u8>>) = "WriteValue";
            virtual(96) fn WriteValue_Il2CppChar11(value: __il::Il2CppChar) = "WriteValue";
            virtual(123) fn WriteValue_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) = "WriteValue";
            virtual(86) fn WriteValue_Il2CppString1(value: __il::Gc<__il::Il2CppString>) = "WriteValue";
            virtual(103) fn WriteValue_TimeSpan18(value: crate::System::TimeSpan) = "WriteValue";
            virtual(122) fn WriteValue_Uri20(value: __il::Gc<crate::System::Uri>) = "WriteValue";
            virtual(93) fn WriteValue__cordl_bool8(value: bool) = "WriteValue";
            virtual(91) fn WriteValue_f32_6(value: f32) = "WriteValue";
            virtual(92) fn WriteValue_f64_7(value: f64) = "WriteValue";
            virtual(94) fn WriteValue_i16_9(value: i16) = "WriteValue";
            virtual(87) fn WriteValue_i32_2(value: i32) = "WriteValue";
            virtual(89) fn WriteValue_i64_4(value: i64) = "WriteValue";
            virtual(98) fn WriteValue_i8_13(value: i8) = "WriteValue";
            virtual(95) fn WriteValue_u16_10(value: u16) = "WriteValue";
            virtual(88) fn WriteValue_u32_3(value: u32) = "WriteValue";
            virtual(90) fn WriteValue_u64_5(value: u64) = "WriteValue";
            virtual(97) fn WriteValue_u8_12(value: u8) = "WriteValue";
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_JContainer0(container: __il::Gc<crate::Newtonsoft::Json::Linq::JContainer>) = ".ctor";
            inst fn get_CurrentToken() -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
            inst fn get_Token() -> __il::Gc<crate::Newtonsoft::Json::Linq::JToken>;
        }
    }
}
