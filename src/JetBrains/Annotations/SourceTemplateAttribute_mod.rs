use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+SourceTemplateAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "SourceTemplateAttribute", feature = "JetBrains+Annotations+SourceTemplateAttribute")]
    class SourceTemplateAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
