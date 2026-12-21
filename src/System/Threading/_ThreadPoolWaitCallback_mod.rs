use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+_ThreadPoolWaitCallback")]
cordl_type! {
    #[il2cpp("System.Threading", "_ThreadPoolWaitCallback", feature = "System+Threading+_ThreadPoolWaitCallback")]
    class _ThreadPoolWaitCallback: __il::Il2CppObject {
        methods {
            static fn PerformWaitCallback() -> bool;
        }
    }
}
