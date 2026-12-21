use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+EventArgs")]
cordl_type! {
    #[il2cpp("System", "EventArgs", feature = "System+EventArgs")]
    class EventArgs: __il::Il2CppObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
