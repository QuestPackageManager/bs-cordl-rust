use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+MustUseReturnValueAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "MustUseReturnValueAttribute", feature = "JetBrains+Annotations+MustUseReturnValueAttribute")]
    class MustUseReturnValueAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
