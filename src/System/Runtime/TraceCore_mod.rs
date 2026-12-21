use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+TraceCore")]
cordl_type! {
    #[il2cpp("System.Runtime", "TraceCore", feature = "System+Runtime+TraceCore")]
    class TraceCore: __il::Il2CppObject {
        methods {
            static fn ActionItemCallbackInvokedIsEnabled(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>) -> bool;
            static fn ActionItemScheduledIsEnabled(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>) -> bool;
            static fn AppDomainUnload(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>, appdomainName: __il::Gc<__il::Il2CppString>, processName: __il::Gc<__il::Il2CppString>, processId: __il::Gc<__il::Il2CppString>);
            static fn AppDomainUnloadIsEnabled(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>) -> bool;
            static fn CreateEventDescriptors();
            static fn EnsureEventDescriptors();
            static fn HandledException(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>, param0: __il::Gc<__il::Il2CppString>, exception: __il::Gc<crate::System::Exception>);
            static fn HandledExceptionError(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>, param0: __il::Gc<__il::Il2CppString>, exception: __il::Gc<crate::System::Exception>);
            static fn HandledExceptionErrorIsEnabled(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>) -> bool;
            static fn HandledExceptionIsEnabled(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>) -> bool;
            static fn HandledExceptionVerbose(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>, param0: __il::Gc<__il::Il2CppString>, exception: __il::Gc<crate::System::Exception>);
            static fn HandledExceptionVerboseIsEnabled(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>) -> bool;
            static fn HandledExceptionWarning(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>, param0: __il::Gc<__il::Il2CppString>, exception: __il::Gc<crate::System::Exception>);
            static fn HandledExceptionWarningIsEnabled(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>) -> bool;
            static fn IsEtwEventEnabled(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>, eventIndex: i32) -> bool;
            static fn ThrowingException(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>, param0: __il::Gc<__il::Il2CppString>, param1: __il::Gc<__il::Il2CppString>, exception: __il::Gc<crate::System::Exception>);
            static fn ThrowingExceptionIsEnabled(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>) -> bool;
            static fn TraceCodeEventLogCritical(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>, traceRecord: __il::Gc<crate::System::Runtime::Diagnostics::TraceRecord>);
            static fn TraceCodeEventLogCriticalIsEnabled(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>) -> bool;
            static fn TraceCodeEventLogError(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>, traceRecord: __il::Gc<crate::System::Runtime::Diagnostics::TraceRecord>);
            static fn TraceCodeEventLogErrorIsEnabled(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>) -> bool;
            static fn TraceCodeEventLogInfo(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>, traceRecord: __il::Gc<crate::System::Runtime::Diagnostics::TraceRecord>);
            static fn TraceCodeEventLogInfoIsEnabled(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>) -> bool;
            static fn TraceCodeEventLogVerbose(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>, traceRecord: __il::Gc<crate::System::Runtime::Diagnostics::TraceRecord>);
            static fn TraceCodeEventLogVerboseIsEnabled(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>) -> bool;
            static fn TraceCodeEventLogWarning(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>, traceRecord: __il::Gc<crate::System::Runtime::Diagnostics::TraceRecord>);
            static fn TraceCodeEventLogWarningIsEnabled(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>) -> bool;
            static fn UnhandledException(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>, param0: __il::Gc<__il::Il2CppString>, exception: __il::Gc<crate::System::Exception>);
            static fn UnhandledExceptionIsEnabled(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>) -> bool;
            static fn WriteEtwEvent_EtwDiagnosticTrace_i32_EventTraceActivity_Il2CppString_Il2CppString2(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>, eventIndex: i32, eventParam0: __il::Gc<crate::System::Runtime::Diagnostics::EventTraceActivity>, eventParam1: __il::Gc<__il::Il2CppString>, eventParam2: __il::Gc<__il::Il2CppString>) -> bool = "WriteEtwEvent";
            static fn WriteEtwEvent_Il2CppString1(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>, eventIndex: i32, eventParam0: __il::Gc<crate::System::Runtime::Diagnostics::EventTraceActivity>, eventParam1: __il::Gc<__il::Il2CppString>, eventParam2: __il::Gc<__il::Il2CppString>, eventParam3: __il::Gc<__il::Il2CppString>) -> bool = "WriteEtwEvent";
            static fn WriteEtwEvent_Il2CppString_Il2CppString0(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>, eventIndex: i32, eventParam0: __il::Gc<crate::System::Runtime::Diagnostics::EventTraceActivity>, eventParam1: __il::Gc<__il::Il2CppString>, eventParam2: __il::Gc<__il::Il2CppString>, eventParam3: __il::Gc<__il::Il2CppString>, eventParam4: __il::Gc<__il::Il2CppString>) -> bool = "WriteEtwEvent";
            static fn WriteTraceSource(trace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>, eventIndex: i32, description: __il::Gc<__il::Il2CppString>, payload: crate::System::Runtime::TracePayload);
            static fn get_Culture() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            static fn get_ResourceManager() -> __il::Gc<crate::System::Resources::ResourceManager>;
        }
    }
}
