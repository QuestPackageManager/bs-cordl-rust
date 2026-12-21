use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+RazorHelperCommonAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "RazorHelperCommonAttribute", feature = "JetBrains+Annotations+RazorHelperCommonAttribute")]
    class RazorHelperCommonAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
