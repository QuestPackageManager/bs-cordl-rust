use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PathRef")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PathRef", feature = "UnityEngine+UIElements+PathRef")]
    class PathRef: __il::Il2CppObject {
        fields {
            pub m_Path: crate::Unity::Properties::PropertyPath,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_IsEmpty() -> bool;
            inst fn get_path() -> crate::Unity::Properties::PropertyPath as __il::ByRefMut<crate::Unity::Properties::PropertyPath>;
        }
    }
}
