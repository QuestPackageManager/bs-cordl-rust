use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Schema+JsonSchemaException")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Schema", "JsonSchemaException", feature = "Newtonsoft+Json+Schema+JsonSchemaException")]
    class JsonSchemaException: crate::Newtonsoft::Json::JsonException, fields_at = 0x8c {
        fields {
            pub _LineNumber_k__BackingField: i32,
            pub _LinePosition_k__BackingField: i32,
            pub _Path_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>);
            ctor fn New_Il2CppString_Exception_Il2CppString_i32_i32_4(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>, path: __il::Gc<__il::Il2CppString>, lineNumber: i32, linePosition: i32);
            ctor fn New_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception_Il2CppString_i32_i32_4(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>, path: __il::Gc<__il::Il2CppString>, lineNumber: i32, linePosition: i32) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_LineNumber() -> i32;
            inst fn get_LinePosition() -> i32;
            inst fn get_Path() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
