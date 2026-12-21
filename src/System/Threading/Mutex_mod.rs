use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+Mutex")]
cordl_type! {
    #[il2cpp("System.Threading", "Mutex", feature = "System+Threading+Mutex")]
    class Mutex: crate::System::Threading::WaitHandle {}
}
