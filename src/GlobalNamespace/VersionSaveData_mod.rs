use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VersionSaveData")]
cordl_type! {
    #[il2cpp("", "VersionSaveData", feature = "VersionSaveData")]
    class VersionSaveData: __il::Il2CppObject {
        fields {
            pub version: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
