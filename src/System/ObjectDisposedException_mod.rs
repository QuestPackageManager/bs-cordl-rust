use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ObjectDisposedException")]
cordl_type! {
    #[il2cpp("System", "ObjectDisposedException", feature = "System+ObjectDisposedException")]
    class ObjectDisposedException: crate::System::InvalidOperationException {
        fields {
            pub _objectName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(10) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_0();
            ctor fn New_Il2CppString1(objectName: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppString2(objectName: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>);
            ctor fn New_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(objectName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString2(objectName: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            virtual(5) fn get_Message() -> __il::Gc<__il::Il2CppString>;
            inst fn get_ObjectName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
