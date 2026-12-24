use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+ValueHandle")]
cordl_type! {
    #[il2cpp("System.Xml", "ValueHandle", feature = "System+Xml+ValueHandle")]
    class ValueHandle: __il::Il2CppObject {
        fields {
            pub bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>,
            pub _cordl_type: crate::System::Xml::ValueHandleType,
            pub offset: i32,
            pub length: i32,
        }
        methods {
            inst fn Equals2(str: __il::Gc<__il::Il2CppString>, checkLower: bool) -> bool;
            inst fn GetBase64(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32);
            inst fn GetChar() -> i32;
            inst fn GetCharText() -> __il::Gc<__il::Il2CppString>;
            inst fn GetCharsText() -> __il::Gc<__il::Il2CppString>;
            inst fn GetDecimal() -> crate::System::Decimal;
            inst fn GetDictionaryString() -> __il::Gc<crate::System::Xml::XmlDictionaryString>;
            inst fn GetDouble() -> f64;
            inst fn GetEscapedCharsText() -> __il::Gc<__il::Il2CppString>;
            inst fn GetGuid() -> crate::System::Guid;
            inst fn GetInt16() -> i32;
            inst fn GetInt32() -> i32;
            inst fn GetInt64() -> i64;
            inst fn GetInt8() -> i32;
            inst fn GetQNameDictionaryText() -> __il::Gc<__il::Il2CppString>;
            inst fn GetSingle() -> f32;
            inst fn GetString() -> __il::Gc<__il::Il2CppString>;
            inst fn GetUInt64() -> u64;
            inst fn GetUnicodeCharsText() -> __il::Gc<__il::Il2CppString>;
            inst fn GetUniqueId() -> __il::Gc<crate::System::Xml::UniqueId>;
            inst fn IsWhitespace() -> bool;
            ctor fn New(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>);
            inst fn SetCharValue(ch: i32);
            inst fn SetDictionaryValue(key: i32);
            inst fn SetQNameValue(prefix: i32, key: i32);
            inst fn SetValue_ValueHandleType0(_cordl_type: crate::System::Xml::ValueHandleType) = "SetValue";
            inst fn SetValue_i32_i32_1(_cordl_type: crate::System::Xml::ValueHandleType, offset: i32, length: i32) = "SetValue";
            inst fn Sign(writer: __il::Gc<crate::System::Xml::XmlSigningNodeWriter>);
            inst fn ToBoolean() -> bool;
            inst fn ToByteArray() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn ToDateTime() -> crate::System::DateTime;
            inst fn ToDecimal() -> crate::System::Decimal;
            inst fn ToDouble() -> f64;
            inst fn ToGuid() -> crate::System::Guid;
            inst fn ToInt() -> i32;
            inst fn ToList() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            inst fn ToLong() -> i64;
            inst fn ToObject() -> __il::Gc<__il::Il2CppObject>;
            inst fn ToSingle() -> f32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn ToTimeSpan() -> crate::System::TimeSpan;
            inst fn ToType() -> __il::Gc<crate::System::Type>;
            inst fn ToULong() -> u64;
            inst fn ToUniqueId() -> __il::Gc<crate::System::Xml::UniqueId>;
            inst fn TryGetByteArrayLength(length: __il::ByRefMut<i32>) -> bool;
            inst fn TryGetDictionaryString(value: __il::ByRefMut<__il::Gc<crate::System::Xml::XmlDictionaryString>>) -> bool;
            inst fn TryReadBase64(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, actual: __il::ByRefMut<i32>) -> bool;
            inst fn TryReadChars(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, offset: i32, count: i32, actual: __il::ByRefMut<i32>) -> bool;
            inst fn TryReadUnicodeChars(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, offset: i32, count: i32, actual: __il::ByRefMut<i32>) -> bool;
            inst fn _ctor(bufferReader: __il::Gc<crate::System::Xml::XmlBufferReader>) = ".ctor";
            static fn get_Base64Encoding() -> __il::Gc<crate::System::Text::Base64Encoding>;
        }
    }
}
