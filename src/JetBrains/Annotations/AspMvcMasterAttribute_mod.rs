use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+AspMvcMasterAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "AspMvcMasterAttribute", feature = "JetBrains+Annotations+AspMvcMasterAttribute")]
    class AspMvcMasterAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
