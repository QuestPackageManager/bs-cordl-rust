use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Tasks+TaskSchedulerException")]
cordl_type! {
    #[il2cpp("System.Threading.Tasks", "TaskSchedulerException", feature = "System+Threading+Tasks+TaskSchedulerException")]
    class TaskSchedulerException: crate::System::Exception {
        methods {
            ctor fn New_0();
            ctor fn New_Exception1(innerException: __il::Gc<crate::System::Exception>);
            ctor fn New_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Exception1(innerException: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
