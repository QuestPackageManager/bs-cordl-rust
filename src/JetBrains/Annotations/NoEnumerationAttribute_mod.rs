use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+NoEnumerationAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "NoEnumerationAttribute", feature = "JetBrains+Annotations+NoEnumerationAttribute")]
    class NoEnumerationAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
