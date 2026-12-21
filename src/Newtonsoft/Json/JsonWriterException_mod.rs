use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonWriterException")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonWriterException", feature = "Newtonsoft+Json+JsonWriterException")]
    class JsonWriterException: crate::Newtonsoft::Json::JsonException {
        fields {
            pub _Path_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn Create_Il2CppString1(path: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>, ex: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::Newtonsoft::Json::JsonWriterException> = "Create";
            static fn Create_JsonWriter0(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, message: __il::Gc<__il::Il2CppString>, ex: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::Newtonsoft::Json::JsonWriterException> = "Create";
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>);
            ctor fn New_Il2CppString_Il2CppString_Exception4(message: __il::Gc<__il::Il2CppString>, path: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>);
            ctor fn New_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_Exception4(message: __il::Gc<__il::Il2CppString>, path: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_Path() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
