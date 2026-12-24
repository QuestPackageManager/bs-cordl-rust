use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ContextBoundObject")]
cordl_type! {
    #[il2cpp("System", "ContextBoundObject", feature = "System+ContextBoundObject")]
    class ContextBoundObject: crate::System::MarshalByRefObject, contract = ContextBoundObject_Methods {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
