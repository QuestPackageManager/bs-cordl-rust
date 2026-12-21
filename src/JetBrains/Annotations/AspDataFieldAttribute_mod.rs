use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+AspDataFieldAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "AspDataFieldAttribute", feature = "JetBrains+Annotations+AspDataFieldAttribute")]
    class AspDataFieldAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
