use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+ManualResetEvent")]
cordl_type! {
    #[il2cpp("System.Threading", "ManualResetEvent", feature = "System+Threading+ManualResetEvent")]
    class ManualResetEvent: crate::System::Threading::EventWaitHandle {
        methods {
            ctor fn New(initialState: bool);
            inst fn _ctor(initialState: bool) = ".ctor";
        }
    }
}
