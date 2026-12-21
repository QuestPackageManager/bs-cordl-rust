use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ThreadStaticAttribute")]
cordl_type! {
    #[il2cpp("System", "ThreadStaticAttribute", feature = "System+ThreadStaticAttribute")]
    class ThreadStaticAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
