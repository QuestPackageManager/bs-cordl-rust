use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+TargetInvocationException")]
cordl_type! {
    #[il2cpp("System.Reflection", "TargetInvocationException", feature = "System+Reflection+TargetInvocationException")]
    class TargetInvocationException: crate::System::ApplicationException {
        methods {
            ctor fn New_Exception0(inner: __il::Gc<crate::System::Exception>);
            ctor fn New_Il2CppString_Exception1(message: __il::Gc<__il::Il2CppString>, inner: __il::Gc<crate::System::Exception>);
            ctor fn New_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_Exception0(inner: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception1(message: __il::Gc<__il::Il2CppString>, inner: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
