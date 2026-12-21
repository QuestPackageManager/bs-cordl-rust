use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+SemaphoreFullException")]
cordl_type! {
    #[il2cpp("System.Threading", "SemaphoreFullException", feature = "System+Threading+SemaphoreFullException")]
    class SemaphoreFullException: crate::System::SystemException {
        methods {
            ctor fn New_0();
            ctor fn New_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
