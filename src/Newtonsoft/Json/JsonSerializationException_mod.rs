use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonSerializationException")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonSerializationException", feature = "Newtonsoft+Json+JsonSerializationException")]
    class JsonSerializationException: crate::Newtonsoft::Json::JsonException, fields_at = 0x8c {
        fields {
            pub _LineNumber_k__BackingField: i32,
            pub _LinePosition_k__BackingField: i32,
            pub _Path_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn Create_IJsonLineInfo_Il2CppString_Exception2(lineInfo: __il::Gc<crate::Newtonsoft::Json::IJsonLineInfo>, path: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>, ex: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::Newtonsoft::Json::JsonSerializationException> = "Create";
            static fn Create_JsonReader0(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, message: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Newtonsoft::Json::JsonSerializationException> = "Create";
            static fn Create_JsonReader_Exception1(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, message: __il::Gc<__il::Il2CppString>, ex: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::Newtonsoft::Json::JsonSerializationException> = "Create";
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>);
            ctor fn New_Il2CppString_Il2CppString_i32_i32_Exception4(message: __il::Gc<__il::Il2CppString>, path: __il::Gc<__il::Il2CppString>, lineNumber: i32, linePosition: i32, innerException: __il::Gc<crate::System::Exception>);
            ctor fn New_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_i32_i32_Exception4(message: __il::Gc<__il::Il2CppString>, path: __il::Gc<__il::Il2CppString>, lineNumber: i32, linePosition: i32, innerException: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_LineNumber() -> i32;
            inst fn get_LinePosition() -> i32;
            inst fn get_Path() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
