use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Diagnostics+DiagnosticTraceSource")]
cordl_type! {
    #[il2cpp("System.Runtime.Diagnostics", "DiagnosticTraceSource", feature = "System+Runtime+Diagnostics+DiagnosticTraceSource")]
    class DiagnosticTraceSource: crate::System::Diagnostics::TraceSource {
        methods {
            ctor fn New(name: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
