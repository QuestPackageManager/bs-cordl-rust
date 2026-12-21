use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+RazorWriteMethodAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "RazorWriteMethodAttribute", feature = "JetBrains+Annotations+RazorWriteMethodAttribute")]
    class RazorWriteMethodAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
