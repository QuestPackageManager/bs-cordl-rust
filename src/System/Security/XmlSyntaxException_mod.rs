use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+XmlSyntaxException")]
cordl_type! {
    #[il2cpp("System.Security", "XmlSyntaxException", feature = "System+Security+XmlSyntaxException")]
    class XmlSyntaxException: crate::System::SystemException {
        methods {
            ctor fn New_0();
            ctor fn New_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_i32_1(lineNumber: i32);
            ctor fn New_i32_Il2CppString2(lineNumber: i32, message: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor_i32_1(lineNumber: i32) = ".ctor";
            inst fn _ctor_i32_Il2CppString2(lineNumber: i32, message: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
