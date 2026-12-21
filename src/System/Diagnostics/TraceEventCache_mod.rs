use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+TraceEventCache")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "TraceEventCache", feature = "System+Diagnostics+TraceEventCache")]
    class TraceEventCache: __il::Il2CppObject {
        fields {
            pub timeStamp: i64,
            pub dateTime: crate::System::DateTime,
            pub stackTrace: __il::Gc<__il::Il2CppString>,
        }
        methods {
            static fn GetProcessId() -> i32;
            static fn GetThreadId() -> i32;
            static fn InitProcessInfo();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Callstack() -> __il::Gc<__il::Il2CppString>;
            inst fn get_DateTime() -> crate::System::DateTime;
            inst fn get_LogicalOperationStack() -> __il::Gc<crate::System::Collections::Stack>;
            inst fn get_ProcessId() -> i32;
            inst fn get_ThreadId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Timestamp() -> i64;
        }
    }
}
