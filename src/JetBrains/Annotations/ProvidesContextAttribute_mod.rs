use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+ProvidesContextAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "ProvidesContextAttribute", feature = "JetBrains+Annotations+ProvidesContextAttribute")]
    class ProvidesContextAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
