use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseUxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseUxmlTraits", feature = "UnityEngine+UIElements+BaseUxmlTraits")]
    class BaseUxmlTraits: __il::Il2CppObject, contract = BaseUxmlTraits_Methods {
        fields {
            pub _canHaveAnyAttribute_k__BackingField: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_canHaveAnyAttribute(value: bool);
        }
    }
}
