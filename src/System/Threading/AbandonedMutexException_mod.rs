use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+AbandonedMutexException")]
cordl_type! {
    #[il2cpp("System.Threading", "AbandonedMutexException", feature = "System+Threading+AbandonedMutexException")]
    class AbandonedMutexException: crate::System::SystemException, fields_at = 0x8c {
        fields {
            pub _mutexIndex: i32,
            pub _mutex: __il::Gc<crate::System::Threading::Mutex>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_i32_WaitHandle1(location: i32, handle: __il::Gc<crate::System::Threading::WaitHandle>);
            inst fn SetupException(location: i32, handle: __il::Gc<crate::System::Threading::WaitHandle>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor_i32_WaitHandle1(location: i32, handle: __il::Gc<crate::System::Threading::WaitHandle>) = ".ctor";
        }
    }
}
