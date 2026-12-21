use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CallbackException")]
cordl_type! {
    #[il2cpp("System.Runtime", "CallbackException", feature = "System+Runtime+CallbackException")]
    class CallbackException: crate::System::Runtime::FatalException {
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString_Exception1(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>);
            ctor fn New_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_Exception1(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
