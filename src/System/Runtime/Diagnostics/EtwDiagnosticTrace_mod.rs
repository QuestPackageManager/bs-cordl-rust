use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Diagnostics+EtwDiagnosticTrace")]
cordl_type! {
    #[il2cpp("System.Runtime.Diagnostics", "EtwDiagnosticTrace", feature = "System+Runtime+Diagnostics+EtwDiagnosticTrace")]
    class EtwDiagnosticTrace: crate::System::Runtime::Diagnostics::DiagnosticTraceBase {
        fields {
            pub etwProvider: __il::Gc<crate::System::Runtime::Diagnostics::EtwProvider>,
            pub etwProviderId: crate::System::Guid,
        }
        types {
            #[cfg(feature = "System+Runtime+Diagnostics+EtwDiagnosticTrace+StringBuilderPool")]
            pub StringBuilderPool = crate::System::Runtime::Diagnostics::EtwDiagnosticTrace_StringBuilderPool;
        }
        methods {
            static fn BuildTrace(eventDescriptor: __il::ByRefMut<crate::System::Runtime::Diagnostics::EventDescriptor>, description: __il::Gc<__il::Il2CppString>, payload: crate::System::Runtime::TracePayload, msdnTraceCode: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn CreateEtwProvider(etwProviderId: crate::System::Guid);
            inst fn CreateTraceSource();
            static fn ExceptionToTraceString(exception: __il::Gc<crate::System::Exception>, maxTraceStringLength: i32) -> __il::Gc<__il::Il2CppString>;
            static fn GenerateLegacyTraceCode(eventDescriptor: __il::ByRefMut<crate::System::Runtime::Diagnostics::EventDescriptor>, msdnTraceCode: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, legacyEventId: __il::ByRefMut<i32>);
            static fn GenerateMsdnTraceCode(traceSource: __il::Gc<__il::Il2CppString>, traceCodeString: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetExceptionData(exception: __il::Gc<crate::System::Exception>) -> __il::Gc<__il::Il2CppString>;
            static fn GetInnerException(exception: __il::Gc<crate::System::Exception>, remainingLength: i32, remainingAllowedRecursionDepth: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn GetSerializedPayload_Il2CppObject_TraceRecord_Exception0(source: __il::Gc<__il::Il2CppObject>, traceRecord: __il::Gc<crate::System::Runtime::Diagnostics::TraceRecord>, exception: __il::Gc<crate::System::Exception>) -> crate::System::Runtime::TracePayload = "GetSerializedPayload";
            inst fn GetSerializedPayload__cordl_bool1(source: __il::Gc<__il::Il2CppObject>, traceRecord: __il::Gc<crate::System::Runtime::Diagnostics::TraceRecord>, exception: __il::Gc<crate::System::Exception>, getServiceReference: bool) -> crate::System::Runtime::TracePayload = "GetSerializedPayload";
            virtual(8) fn IsEnabled() -> bool;
            inst fn IsEtwEventEnabled(eventDescriptor: __il::ByRefMut<crate::System::Runtime::Diagnostics::EventDescriptor>, fullCheck: bool) -> bool;
            static fn LookupChannel(traceChannel: crate::System::Runtime::TraceChannel) -> __il::Gc<__il::Il2CppString>;
            ctor fn New(traceSourceName: __il::Gc<__il::Il2CppString>, etwProviderId: crate::System::Guid);
            virtual(7) fn OnShutdownTracing();
            virtual(6) fn OnUnhandledException(exception: __il::Gc<crate::System::Exception>);
            inst fn SetEnd2EndActivityTracingEnabled(isEnd2EndTracingEnabled: bool);
            virtual(5) fn ShouldTrace(level: crate::System::Runtime::TraceEventLevel) -> bool;
            inst fn ShouldTraceToEtw(level: crate::System::Runtime::TraceEventLevel) -> bool;
            inst fn ShutdownEtwProvider();
            inst fn ShutdownTraceSource();
            virtual(9) fn TraceEventLogEvent(_cordl_type: crate::System::Diagnostics::TraceEventType, traceRecord: __il::Gc<crate::System::Runtime::Diagnostics::TraceRecord>);
            static fn WriteExceptionToTraceString(xml: __il::Gc<crate::System::Xml::XmlTextWriter>, exception: __il::Gc<crate::System::Exception>, remainingLength: i32, remainingAllowedRecursionDepth: i32);
            static fn WriteStartElement(xml: __il::Gc<crate::System::Xml::XmlTextWriter>, localName: __il::Gc<__il::Il2CppString>, remainingLength: __il::ByRefMut<i32>) -> bool;
            inst fn WriteTraceSource(eventDescriptor: __il::ByRefMut<crate::System::Runtime::Diagnostics::EventDescriptor>, description: __il::Gc<__il::Il2CppString>, payload: crate::System::Runtime::TracePayload);
            static fn WriteXmlElementString(xml: __il::Gc<crate::System::Xml::XmlTextWriter>, localName: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>, remainingLength: __il::ByRefMut<i32>) -> bool;
            inst fn _ctor(traceSourceName: __il::Gc<__il::Il2CppString>, etwProviderId: crate::System::Guid) = ".ctor";
            static fn get_DefaultEtwProviderId() -> crate::System::Guid;
            inst fn get_EtwProvider() -> __il::Gc<crate::System::Runtime::Diagnostics::EtwProvider>;
            inst fn get_EtwTracingEnabled() -> bool;
            inst fn get_IsEtwProviderEnabled() -> bool;
            inst fn get_RefreshState() -> __il::Gc<crate::System::Action>;
            inst fn set_RefreshState(value: __il::Gc<crate::System::Action>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Runtime+Diagnostics+EtwDiagnosticTrace+StringBuilderPool")]
cordl_type! {
    #[il2cpp("System.Runtime.Diagnostics", "EtwDiagnosticTrace/StringBuilderPool", feature = "System+Runtime+Diagnostics+EtwDiagnosticTrace+StringBuilderPool")]
    class EtwDiagnosticTrace_StringBuilderPool: __il::Il2CppObject {
        methods {
            static fn Return(sb: __il::Gc<crate::System::Text::StringBuilder>);
            static fn Take() -> __il::Gc<crate::System::Text::StringBuilder>;
        }
    }
}
