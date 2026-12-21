use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+BadImageFormatException")]
cordl_type! {
    #[il2cpp("System", "BadImageFormatException", feature = "System+BadImageFormatException")]
    class BadImageFormatException: crate::System::SystemException {
        fields {
            pub _fileName: __il::Gc<__il::Il2CppString>,
            pub _fusionLog: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(10) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, inner: __il::Gc<crate::System::Exception>);
            ctor fn New_Il2CppString_Il2CppString3(message: __il::Gc<__il::Il2CppString>, fileName: __il::Gc<__il::Il2CppString>);
            ctor fn New_SerializationInfo_StreamingContext4(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn SetMessageField();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, inner: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString3(message: __il::Gc<__il::Il2CppString>, fileName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext4(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            virtual(5) fn get_Message() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
