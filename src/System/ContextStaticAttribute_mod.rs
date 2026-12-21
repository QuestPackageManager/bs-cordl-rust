use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ContextStaticAttribute")]
cordl_type! {
    #[il2cpp("System", "ContextStaticAttribute", feature = "System+ContextStaticAttribute")]
    class ContextStaticAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
