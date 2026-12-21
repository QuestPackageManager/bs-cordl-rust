use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+NotNullAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "NotNullAttribute", feature = "JetBrains+Annotations+NotNullAttribute")]
    class NotNullAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
