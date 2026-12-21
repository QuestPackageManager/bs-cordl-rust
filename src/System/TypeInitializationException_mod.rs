use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+TypeInitializationException")]
cordl_type! {
    #[il2cpp("System", "TypeInitializationException", feature = "System+TypeInitializationException")]
    class TypeInitializationException: crate::System::SystemException {
        fields {
            pub _typeName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(10) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_0();
            ctor fn New_Il2CppString_Exception1(fullTypeName: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>);
            ctor fn New_Il2CppString_Il2CppString_Exception2(fullTypeName: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>);
            ctor fn New_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_Exception1(fullTypeName: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_Exception2(fullTypeName: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_TypeName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
