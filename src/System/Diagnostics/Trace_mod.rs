use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+Trace")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "Trace", feature = "System+Diagnostics+Trace")]
    class Trace: __il::Il2CppObject {
        methods {
            static fn get_AutoFlush() -> bool;
            static fn get_CorrelationManager() -> __il::Gc<crate::System::Diagnostics::CorrelationManager>;
            static fn get_Listeners() -> __il::Gc<crate::System::Diagnostics::TraceListenerCollection>;
        }
    }
}
