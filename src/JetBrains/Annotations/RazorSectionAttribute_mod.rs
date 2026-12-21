use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+RazorSectionAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "RazorSectionAttribute", feature = "JetBrains+Annotations+RazorSectionAttribute")]
    class RazorSectionAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
