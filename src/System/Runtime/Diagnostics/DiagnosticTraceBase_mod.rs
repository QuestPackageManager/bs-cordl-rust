use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Diagnostics+DiagnosticTraceBase")]
cordl_type! {
    #[il2cpp("System.Runtime.Diagnostics", "DiagnosticTraceBase", feature = "System+Runtime+Diagnostics+DiagnosticTraceBase")]
    class DiagnosticTraceBase: __il::Il2CppObject, contract = DiagnosticTraceBase_Methods {
        fields {
            pub thisLock: __il::Gc<__il::Il2CppObject>,
            pub tracingEnabled: bool,
            pub calledShutdown: bool,
            pub haveListeners: bool,
            pub level: crate::System::Diagnostics::SourceLevels,
            pub TraceSourceName: __il::Gc<__il::Il2CppString>,
            pub traceSource: __il::Gc<crate::System::Diagnostics::TraceSource>,
            pub eventSourceName: __il::Gc<__il::Il2CppString>,
            pub _LastFailure_k__BackingField: crate::System::DateTime,
        }
        methods {
            inst fn AddDomainEventHandlersForCleanup();
            static fn CreateDefaultSourceString(source: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            static fn CreateSourceString(source: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString>;
            inst fn ExitOrUnloadEventHandler(sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::System::EventArgs>);
            inst fn FixLevel(level: crate::System::Diagnostics::SourceLevels) -> crate::System::Diagnostics::SourceLevels;
            abstract(8) fn IsEnabled() -> bool;
            inst fn LogTraceFailure(traceString: __il::Gc<__il::Il2CppString>, exception: __il::Gc<crate::System::Exception>);
            ctor fn New(traceSourceName: __il::Gc<__il::Il2CppString>);
            virtual(4) fn OnSetLevel(level: crate::System::Diagnostics::SourceLevels);
            abstract(7) fn OnShutdownTracing();
            abstract(6) fn OnUnhandledException(exception: __il::Gc<crate::System::Exception>);
            inst fn SetLevel(level: crate::System::Diagnostics::SourceLevels);
            inst fn SetTraceSource(traceSource: __il::Gc<crate::System::Diagnostics::TraceSource>);
            inst fn ShouldTraceToTraceSource(level: crate::System::Runtime::TraceEventLevel) -> bool;
            virtual(5) fn ShouldTrace_TraceEventLevel0(level: crate::System::Runtime::TraceEventLevel) -> bool = "ShouldTrace";
            inst fn ShouldTrace_TraceEventType1(_cordl_type: crate::System::Diagnostics::TraceEventType) -> bool = "ShouldTrace";
            inst fn ShutdownTracing();
            static fn StackTraceString(exception: __il::Gc<crate::System::Exception>) -> __il::Gc<__il::Il2CppString>;
            abstract(9) fn TraceEventLogEvent(_cordl_type: crate::System::Diagnostics::TraceEventType, traceRecord: __il::Gc<crate::System::Runtime::Diagnostics::TraceRecord>);
            inst fn UnhandledExceptionHandler(sender: __il::Gc<__il::Il2CppObject>, args: __il::Gc<crate::System::UnhandledExceptionEventArgs>);
            static fn UnsafeRemoveDefaultTraceListener(traceSource: __il::Gc<crate::System::Diagnostics::TraceSource>);
            static fn XmlEncode(text: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(traceSourceName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_CalledShutdown() -> bool;
            inst fn get_EventSourceName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_HaveListeners() -> bool;
            inst fn get_LastFailure() -> crate::System::DateTime;
            inst fn get_Level() -> crate::System::Diagnostics::SourceLevels;
            static fn get_ProcessId() -> i32;
            static fn get_ProcessName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_TraceSource() -> __il::Gc<crate::System::Diagnostics::TraceSource>;
            inst fn get_TracingEnabled() -> bool;
            inst fn set_EventSourceName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_LastFailure(value: crate::System::DateTime);
        }
    }
}
