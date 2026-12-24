use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Bson+BsonWriter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Bson", "BsonWriter", feature = "Newtonsoft+Json+Bson+BsonWriter")]
    class BsonWriter: crate::Newtonsoft::Json::JsonWriter {
        fields {
            pub _writer: __il::Gc<crate::Newtonsoft::Json::Bson::BsonBinaryWriter>,
            pub _root: __il::Gc<crate::Newtonsoft::Json::Bson::BsonToken>,
            pub _parent: __il::Gc<crate::Newtonsoft::Json::Bson::BsonToken>,
            pub _propertyName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn AddParent(container: __il::Gc<crate::Newtonsoft::Json::Bson::BsonToken>);
            inst fn AddToken(token: __il::Gc<crate::Newtonsoft::Json::Bson::BsonToken>);
            inst fn AddValue(value: __il::Gc<__il::Il2CppObject>, _cordl_type: crate::Newtonsoft::Json::Bson::BsonType);
            virtual(67) fn Close();
            virtual(66) fn Flush();
            ctor fn New_BinaryWriter1(writer: __il::Gc<crate::System::IO::BinaryWriter>);
            ctor fn New_Stream0(stream: __il::Gc<crate::System::IO::Stream>);
            inst fn RemoveParent();
            virtual(124) fn WriteComment(text: __il::Gc<__il::Il2CppString>);
            virtual(78) fn WriteEnd(token: crate::Newtonsoft::Json::JsonToken);
            virtual(82) fn WriteNull();
            inst fn WriteObjectId(value: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(74) fn WritePropertyName(name: __il::Gc<__il::Il2CppString>);
            virtual(84) fn WriteRaw(json: __il::Gc<__il::Il2CppString>);
            virtual(85) fn WriteRawValue(json: __il::Gc<__il::Il2CppString>);
            inst fn WriteRegex(pattern: __il::Gc<__il::Il2CppString>, options: __il::Gc<__il::Il2CppString>);
            virtual(70) fn WriteStartArray();
            virtual(72) fn WriteStartConstructor(name: __il::Gc<__il::Il2CppString>);
            virtual(68) fn WriteStartObject();
            virtual(83) fn WriteUndefined();
            virtual(100) fn WriteValue_DateTime15(value: crate::System::DateTime) = "WriteValue";
            virtual(101) fn WriteValue_DateTimeOffset16(value: crate::System::DateTimeOffset) = "WriteValue";
            virtual(99) fn WriteValue_Decimal14(value: crate::System::Decimal) = "WriteValue";
            virtual(102) fn WriteValue_Guid18(value: crate::System::Guid) = "WriteValue";
            virtual(121) fn WriteValue_Il2CppArray17(value: __il::Gc<__il::Il2CppArray<u8>>) = "WriteValue";
            virtual(96) fn WriteValue_Il2CppChar11(value: __il::Il2CppChar) = "WriteValue";
            virtual(123) fn WriteValue_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) = "WriteValue";
            virtual(86) fn WriteValue_Il2CppString1(value: __il::Gc<__il::Il2CppString>) = "WriteValue";
            virtual(103) fn WriteValue_TimeSpan19(value: crate::System::TimeSpan) = "WriteValue";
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
            inst fn _ctor_BinaryWriter1(writer: __il::Gc<crate::System::IO::BinaryWriter>) = ".ctor";
            inst fn _ctor_Stream0(stream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
            inst fn get_DateTimeKindHandling() -> crate::System::DateTimeKind;
            inst fn set_DateTimeKindHandling(value: crate::System::DateTimeKind);
        }
    }
}
