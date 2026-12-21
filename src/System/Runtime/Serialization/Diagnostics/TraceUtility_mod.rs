use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Diagnostics+TraceUtility")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization.Diagnostics", "TraceUtility", feature = "System+Runtime+Serialization+Diagnostics+TraceUtility")]
    class TraceUtility: __il::Il2CppObject {
        methods {
            static fn Trace_TraceEventType_i32_Il2CppString0(severity: crate::System::Diagnostics::TraceEventType, traceCode: i32, traceDescription: __il::Gc<__il::Il2CppString>) = "Trace";
            static fn Trace_TraceRecord1(severity: crate::System::Diagnostics::TraceEventType, traceCode: i32, traceDescription: __il::Gc<__il::Il2CppString>, record: __il::Gc<crate::System::Runtime::Diagnostics::TraceRecord>) = "Trace";
            static fn Trace_TraceRecord_Exception2(severity: crate::System::Diagnostics::TraceEventType, traceCode: i32, traceDescription: __il::Gc<__il::Il2CppString>, record: __il::Gc<crate::System::Runtime::Diagnostics::TraceRecord>, exception: __il::Gc<crate::System::Exception>) = "Trace";
        }
    }
}
