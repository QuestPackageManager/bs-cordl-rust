use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+NoAliasAttribute")]
cordl_type! {
    #[il2cpp("Unity.Burst", "NoAliasAttribute", feature = "Unity+Burst+NoAliasAttribute")]
    class NoAliasAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
