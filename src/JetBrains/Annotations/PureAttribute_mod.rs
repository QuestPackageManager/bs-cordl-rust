use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+PureAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "PureAttribute", feature = "JetBrains+Annotations+PureAttribute")]
    class PureAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
