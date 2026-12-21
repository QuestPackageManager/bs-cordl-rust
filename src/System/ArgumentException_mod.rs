use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ArgumentException")]
cordl_type! {
    #[il2cpp("System", "ArgumentException", feature = "System+ArgumentException")]
    class ArgumentException: crate::System::SystemException {
        fields {
            pub _paramName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(10) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>);
            ctor fn New_Il2CppString_Il2CppString4(message: __il::Gc<__il::Il2CppString>, paramName: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppString_Exception3(message: __il::Gc<__il::Il2CppString>, paramName: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>);
            ctor fn New_SerializationInfo_StreamingContext5(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString4(message: __il::Gc<__il::Il2CppString>, paramName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_Exception3(message: __il::Gc<__il::Il2CppString>, paramName: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext5(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            virtual(5) fn get_Message() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
