use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+TypeLoadException")]
cordl_type! {
    #[il2cpp("System", "TypeLoadException", feature = "System+TypeLoadException")]
    class TypeLoadException: crate::System::SystemException {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub ClassName: __il::Gc<__il::Il2CppString>,
            pub AssemblyName: __il::Gc<__il::Il2CppString>,
            pub MessageArg: __il::Gc<__il::Il2CppString>,
            pub ResourceId: i32,
        }
        methods {
            virtual(10) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppString2(className: __il::Gc<__il::Il2CppString>, assemblyName: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppString_Il2CppString_i32_3(className: __il::Gc<__il::Il2CppString>, assemblyName: __il::Gc<__il::Il2CppString>, messageArg: __il::Gc<__il::Il2CppString>, resourceId: i32);
            ctor fn New_SerializationInfo_StreamingContext4(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn SetMessageField();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString2(className: __il::Gc<__il::Il2CppString>, assemblyName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_Il2CppString_i32_3(className: __il::Gc<__il::Il2CppString>, assemblyName: __il::Gc<__il::Il2CppString>, messageArg: __il::Gc<__il::Il2CppString>, resourceId: i32) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext4(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            virtual(5) fn get_Message() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
