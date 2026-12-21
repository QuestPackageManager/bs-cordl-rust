use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UnityEngineModuleAssembly")]
cordl_type! {
    #[il2cpp("UnityEngine", "UnityEngineModuleAssembly", feature = "UnityEngine+UnityEngineModuleAssembly")]
    class UnityEngineModuleAssembly: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
