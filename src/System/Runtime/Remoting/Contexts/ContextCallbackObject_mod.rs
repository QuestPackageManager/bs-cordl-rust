use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Contexts+ContextCallbackObject")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Contexts", "ContextCallbackObject", feature = "System+Runtime+Remoting+Contexts+ContextCallbackObject")]
    class ContextCallbackObject: crate::System::ContextBoundObject {
        methods {
            inst fn DoCallBack(deleg: __il::Gc<crate::System::Runtime::Remoting::Contexts::CrossContextDelegate>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
