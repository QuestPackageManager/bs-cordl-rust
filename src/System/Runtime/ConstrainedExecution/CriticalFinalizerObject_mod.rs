use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+ConstrainedExecution+CriticalFinalizerObject")]
cordl_type! {
    #[il2cpp("System.Runtime.ConstrainedExecution", "CriticalFinalizerObject", feature = "System+Runtime+ConstrainedExecution+CriticalFinalizerObject")]
    class CriticalFinalizerObject: __il::Il2CppObject, contract = CriticalFinalizerObject_Methods {
        methods {
            virtual(1) fn Finalize();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
