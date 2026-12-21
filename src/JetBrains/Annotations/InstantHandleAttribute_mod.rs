use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+InstantHandleAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "InstantHandleAttribute", feature = "JetBrains+Annotations+InstantHandleAttribute")]
    class InstantHandleAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
