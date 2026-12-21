use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+CanBeNullAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "CanBeNullAttribute", feature = "JetBrains+Annotations+CanBeNullAttribute")]
    class CanBeNullAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
