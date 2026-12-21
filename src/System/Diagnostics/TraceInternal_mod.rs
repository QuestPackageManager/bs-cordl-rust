use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+TraceInternal")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "TraceInternal", feature = "System+Diagnostics+TraceInternal")]
    class TraceInternal: __il::Il2CppObject {
        methods {
            static fn InitializeSettings();
            static fn get_AutoFlush() -> bool;
            static fn get_IndentLevel() -> i32;
            static fn get_IndentSize() -> i32;
            static fn get_Listeners() -> __il::Gc<crate::System::Diagnostics::TraceListenerCollection>;
            static fn get_UseGlobalLock() -> bool;
        }
    }
}
