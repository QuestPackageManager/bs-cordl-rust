use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Diagnostics+EventLogger")]
cordl_type! {
    #[il2cpp("System.Runtime.Diagnostics", "EventLogger", feature = "System+Runtime+Diagnostics+EventLogger")]
    class EventLogger: __il::Il2CppObject {
        fields {
            pub diagnosticTrace: __il::Gc<crate::System::Runtime::Diagnostics::DiagnosticTraceBase>,
            pub eventLogSourceName: __il::Gc<__il::Il2CppString>,
            pub isInPartialTrust: bool,
        }
        methods {
            static fn EventLogEntryTypeFromEventType(_cordl_type: crate::System::Diagnostics::TraceEventType) -> crate::System::Diagnostics::EventLogEntryType;
            inst fn IsInPartialTrust() -> bool;
            inst fn LogEvent(_cordl_type: crate::System::Diagnostics::TraceEventType, eventLogCategory: u16, eventId: u32, shouldTrace: bool, values: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            ctor fn New_0();
            ctor fn New_Il2CppString_DiagnosticTraceBase1(eventLogSourceName: __il::Gc<__il::Il2CppString>, diagnosticTrace: __il::Gc<crate::System::Runtime::Diagnostics::DiagnosticTraceBase>);
            static fn NormalizeEventLogParameter(eventLogParameter: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn SafeLogEvent(_cordl_type: crate::System::Diagnostics::TraceEventType, eventLogCategory: u16, eventId: u32, shouldTrace: bool, values: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn SafeSetLogSourceName(eventLogSourceName: __il::Gc<__il::Il2CppString>);
            inst fn SetLogSourceName(eventLogSourceName: __il::Gc<__il::Il2CppString>, diagnosticTrace: __il::Gc<crate::System::Runtime::Diagnostics::DiagnosticTraceBase>);
            static fn UnsafeCreateEventLogger(eventLogSourceName: __il::Gc<__il::Il2CppString>, diagnosticTrace: __il::Gc<crate::System::Runtime::Diagnostics::DiagnosticTraceBase>) -> __il::Gc<crate::System::Runtime::Diagnostics::EventLogger>;
            inst fn UnsafeGetProcessId() -> i32;
            inst fn UnsafeGetProcessName() -> __il::Gc<__il::Il2CppString>;
            inst fn UnsafeLogEvent(_cordl_type: crate::System::Diagnostics::TraceEventType, eventLogCategory: u16, eventId: u32, shouldTrace: bool, values: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn UnsafeWriteEventLog(_cordl_type: crate::System::Diagnostics::TraceEventType, eventLogCategory: u16, eventId: u32, logValues: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, sidBA: __il::Gc<__il::Il2CppArray<u8>>, stringsRootHandle: crate::System::Runtime::InteropServices::GCHandle);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_DiagnosticTraceBase1(eventLogSourceName: __il::Gc<__il::Il2CppString>, diagnosticTrace: __il::Gc<crate::System::Runtime::Diagnostics::DiagnosticTraceBase>) = ".ctor";
        }
    }
}
