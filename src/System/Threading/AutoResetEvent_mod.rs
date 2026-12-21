use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+AutoResetEvent")]
cordl_type! {
    #[il2cpp("System.Threading", "AutoResetEvent", feature = "System+Threading+AutoResetEvent")]
    class AutoResetEvent: crate::System::Threading::EventWaitHandle {
        methods {
            ctor fn New(initialState: bool);
            inst fn _ctor(initialState: bool) = ".ctor";
        }
    }
}
