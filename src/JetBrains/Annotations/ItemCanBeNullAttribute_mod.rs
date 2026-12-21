use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+ItemCanBeNullAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "ItemCanBeNullAttribute", feature = "JetBrains+Annotations+ItemCanBeNullAttribute")]
    class ItemCanBeNullAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
