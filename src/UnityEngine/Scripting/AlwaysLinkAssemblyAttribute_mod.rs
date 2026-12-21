use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Scripting+AlwaysLinkAssemblyAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Scripting", "AlwaysLinkAssemblyAttribute", feature = "UnityEngine+Scripting+AlwaysLinkAssemblyAttribute")]
    class AlwaysLinkAssemblyAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
