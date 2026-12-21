use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+PrivilegeNotHeldException")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "PrivilegeNotHeldException", feature = "System+Security+AccessControl+PrivilegeNotHeldException")]
    class PrivilegeNotHeldException: crate::System::UnauthorizedAccessException {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _privilegeName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(10) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_0();
            ctor fn New_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
