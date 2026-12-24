use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+TraceListener")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "TraceListener", feature = "System+Diagnostics+TraceListener")]
    class TraceListener: crate::System::MarshalByRefObject, contract = TraceListener_Methods {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub indentLevel: i32,
            pub indentSize: i32,
            pub traceOptions: crate::System::Diagnostics::TraceOptions,
            pub needIndent: bool,
            pub listenerName: __il::Gc<__il::Il2CppString>,
            pub filter: __il::Gc<crate::System::Diagnostics::TraceFilter>,
        }
        methods {
            inst fn Dispose_0() = "Dispose";
            virtual(9) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            virtual(10) fn Flush();
            inst fn IsEnabled(opts: crate::System::Diagnostics::TraceOptions) -> bool;
            ctor fn New(name: __il::Gc<__il::Il2CppString>);
            virtual(14) fn TraceEvent(eventCache: __il::Gc<crate::System::Diagnostics::TraceEventCache>, source: __il::Gc<__il::Il2CppString>, eventType: crate::System::Diagnostics::TraceEventType, id: i32, message: __il::Gc<__il::Il2CppString>);
            abstract(11) fn Write(message: __il::Gc<__il::Il2CppString>);
            inst fn WriteFooter(eventCache: __il::Gc<crate::System::Diagnostics::TraceEventCache>);
            inst fn WriteHeader(source: __il::Gc<__il::Il2CppString>, eventType: crate::System::Diagnostics::TraceEventType, id: i32);
            virtual(12) fn WriteIndent();
            abstract(13) fn WriteLine(message: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Filter() -> __il::Gc<crate::System::Diagnostics::TraceFilter>;
            virtual(8) fn get_IsThreadSafe() -> bool;
            virtual(7) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NeedIndent() -> bool;
            inst fn get_TraceOutputOptions() -> crate::System::Diagnostics::TraceOptions;
            inst fn set_IndentLevel(value: i32);
            inst fn set_IndentSize(value: i32);
            inst fn set_NeedIndent(value: bool);
        }
    }
}
