use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+RazorLayoutAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "RazorLayoutAttribute", feature = "JetBrains+Annotations+RazorLayoutAttribute")]
    class RazorLayoutAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
