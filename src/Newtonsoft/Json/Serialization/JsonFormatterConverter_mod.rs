use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+JsonFormatterConverter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "JsonFormatterConverter", feature = "Newtonsoft+Json+Serialization+JsonFormatterConverter")]
    class JsonFormatterConverter: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Serialization::IFormatterConverter,
        }
        fields {
            pub _reader: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonSerializerInternalReader>,
            pub _contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonISerializableContract>,
            pub _member: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>,
        }
        methods {
            inst fn Convert_Type0(value: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "Convert";
            inst fn Convert_TypeCode1(value: __il::Gc<__il::Il2CppObject>, typeCode: crate::System::TypeCode) -> __il::Gc<__il::Il2CppObject> = "Convert";
            inst fn GetTokenValue<T>(value: __il::Gc<__il::Il2CppObject>) -> T;
            ctor fn New(reader: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonSerializerInternalReader>, contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonISerializableContract>, member: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>);
            inst fn ToBoolean(value: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn ToByte(value: __il::Gc<__il::Il2CppObject>) -> u8;
            inst fn ToChar(value: __il::Gc<__il::Il2CppObject>) -> __il::Il2CppChar;
            inst fn ToDateTime(value: __il::Gc<__il::Il2CppObject>) -> crate::System::DateTime;
            inst fn ToDecimal(value: __il::Gc<__il::Il2CppObject>) -> crate::System::Decimal;
            inst fn ToDouble(value: __il::Gc<__il::Il2CppObject>) -> f64;
            inst fn ToInt16(value: __il::Gc<__il::Il2CppObject>) -> i16;
            inst fn ToInt32(value: __il::Gc<__il::Il2CppObject>) -> i32;
            inst fn ToInt64(value: __il::Gc<__il::Il2CppObject>) -> i64;
            inst fn ToSByte(value: __il::Gc<__il::Il2CppObject>) -> i8;
            inst fn ToSingle(value: __il::Gc<__il::Il2CppObject>) -> f32;
            inst fn ToString(value: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            inst fn ToUInt16(value: __il::Gc<__il::Il2CppObject>) -> u16;
            inst fn ToUInt32(value: __il::Gc<__il::Il2CppObject>) -> u32;
            inst fn ToUInt64(value: __il::Gc<__il::Il2CppObject>) -> u64;
            inst fn _ctor(reader: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonSerializerInternalReader>, contract: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonISerializableContract>, member: __il::Gc<crate::Newtonsoft::Json::Serialization::JsonProperty>) = ".ctor";
        }
    }
}
