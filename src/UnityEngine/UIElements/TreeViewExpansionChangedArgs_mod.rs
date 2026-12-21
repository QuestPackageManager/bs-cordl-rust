use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TreeViewExpansionChangedArgs")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TreeViewExpansionChangedArgs", feature = "UnityEngine+UIElements+TreeViewExpansionChangedArgs")]
    class TreeViewExpansionChangedArgs: __il::Il2CppObject {
        fields {
            pub _id_k__BackingField: i32,
            pub _isExpanded_k__BackingField: bool,
            pub _isAppliedToAllChildren_k__BackingField: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_id(value: i32);
            inst fn set_isAppliedToAllChildren(value: bool);
            inst fn set_isExpanded(value: bool);
        }
    }
}
