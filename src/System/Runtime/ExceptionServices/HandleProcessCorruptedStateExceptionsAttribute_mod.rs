use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Runtime+ExceptionServices+HandleProcessCorruptedStateExceptionsAttribute"
)]
cordl_type! {
    #[il2cpp("System.Runtime.ExceptionServices", "HandleProcessCorruptedStateExceptionsAttribute", feature = "System+Runtime+ExceptionServices+HandleProcessCorruptedStateExceptionsAttribute")]
    class HandleProcessCorruptedStateExceptionsAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
