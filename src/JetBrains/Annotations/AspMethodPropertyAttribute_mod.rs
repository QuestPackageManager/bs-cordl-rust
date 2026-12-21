use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+AspMethodPropertyAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "AspMethodPropertyAttribute", feature = "JetBrains+Annotations+AspMethodPropertyAttribute")]
    class AspMethodPropertyAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
