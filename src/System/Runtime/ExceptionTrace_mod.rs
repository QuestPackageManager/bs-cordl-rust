use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+ExceptionTrace")]
cordl_type! {
    #[il2cpp("System.Runtime", "ExceptionTrace", feature = "System+Runtime+ExceptionTrace")]
    class ExceptionTrace: __il::Il2CppObject {
        fields {
            pub eventSourceName: __il::Gc<__il::Il2CppString>,
            pub diagnosticTrace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>,
        }
        methods {
            inst fn ArgumentOutOfRange(paramName: __il::Gc<__il::Il2CppString>, actualValue: __il::Gc<__il::Il2CppObject>, message: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::ArgumentOutOfRangeException>;
            inst fn BreakOnException(exception: __il::Gc<crate::System::Exception>);
            ctor fn New(eventSourceName: __il::Gc<__il::Il2CppString>, diagnosticTrace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>);
            inst fn TraceException_Il2CppString1<TException>(exception: TException, eventSource: __il::Gc<__il::Il2CppString>) -> TException = "TraceException";
            inst fn TraceException_TException0<TException>(exception: TException) -> TException = "TraceException";
            inst fn TraceHandledException(exception: __il::Gc<crate::System::Exception>, traceEventType: crate::System::Diagnostics::TraceEventType);
            inst fn _ctor(eventSourceName: __il::Gc<__il::Il2CppString>, diagnosticTrace: __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>) = ".ctor";
        }
    }
}
