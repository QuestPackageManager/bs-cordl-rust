use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+ItemNotNullAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "ItemNotNullAttribute", feature = "JetBrains+Annotations+ItemNotNullAttribute")]
    class ItemNotNullAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
