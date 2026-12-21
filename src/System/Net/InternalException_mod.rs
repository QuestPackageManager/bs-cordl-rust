use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+InternalException")]
cordl_type! {
    #[il2cpp("System.Net", "InternalException", feature = "System+Net+InternalException")]
    class InternalException: crate::System::SystemException {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
