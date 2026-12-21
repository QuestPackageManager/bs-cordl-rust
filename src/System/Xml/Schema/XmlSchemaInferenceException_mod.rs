use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaInferenceException")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaInferenceException", feature = "System+Xml+Schema+XmlSchemaInferenceException")]
    class XmlSchemaInferenceException: crate::System::Xml::Schema::XmlSchemaException {
        methods {
            virtual(10) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_1();
            ctor fn New_Il2CppString_Il2CppString2(res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_i32_i32_3(res: __il::Gc<__il::Il2CppString>, lineNumber: i32, linePosition: i32);
            ctor fn New_SerializationInfo_StreamingContext0(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString2(res: __il::Gc<__il::Il2CppString>, arg: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_i32_i32_3(res: __il::Gc<__il::Il2CppString>, lineNumber: i32, linePosition: i32) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext0(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
