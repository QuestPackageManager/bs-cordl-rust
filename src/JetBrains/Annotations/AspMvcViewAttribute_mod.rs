use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+AspMvcViewAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "AspMvcViewAttribute", feature = "JetBrains+Annotations+AspMvcViewAttribute")]
    class AspMvcViewAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
