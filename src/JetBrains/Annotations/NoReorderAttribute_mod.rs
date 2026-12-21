use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+NoReorderAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "NoReorderAttribute", feature = "JetBrains+Annotations+NoReorderAttribute")]
    class NoReorderAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
