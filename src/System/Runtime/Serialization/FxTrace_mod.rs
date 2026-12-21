use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+FxTrace")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "FxTrace", feature = "System+Runtime+Serialization+FxTrace")]
    class FxTrace: __il::Il2CppObject {
        methods {
            static fn IsEventEnabled(index: i32) -> bool;
            static fn UpdateEventDefinitions(ed: __il::Gc<__il::Il2CppArray<crate::System::Runtime::Diagnostics::EventDescriptor>>, events: __il::Gc<__il::Il2CppArray<u16>>);
            static fn get_Trace() -> __il::Gc<crate::System::Runtime::Diagnostics::EtwDiagnosticTrace>;
        }
    }
}
