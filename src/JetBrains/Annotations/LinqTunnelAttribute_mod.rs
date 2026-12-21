use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+LinqTunnelAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "LinqTunnelAttribute", feature = "JetBrains+Annotations+LinqTunnelAttribute")]
    class LinqTunnelAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
