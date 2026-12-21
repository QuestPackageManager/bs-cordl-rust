use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+TraceLevelHelper")]
cordl_type! {
    #[il2cpp("System.Runtime", "TraceLevelHelper", feature = "System+Runtime+TraceLevelHelper")]
    class TraceLevelHelper: __il::Il2CppObject {
        methods {
            static fn GetTraceEventType(level: crate::System::Runtime::TraceEventLevel) -> crate::System::Diagnostics::TraceEventType;
            static fn LookupSeverity(level: crate::System::Runtime::TraceEventLevel, opcode: crate::System::Runtime::TraceEventOpcode) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
