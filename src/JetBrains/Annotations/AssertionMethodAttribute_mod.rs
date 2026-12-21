use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+AssertionMethodAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "AssertionMethodAttribute", feature = "JetBrains+Annotations+AssertionMethodAttribute")]
    class AssertionMethodAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
