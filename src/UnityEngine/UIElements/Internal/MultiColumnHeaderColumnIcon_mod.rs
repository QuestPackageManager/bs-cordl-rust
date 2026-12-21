use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Internal+MultiColumnHeaderColumnIcon")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Internal", "MultiColumnHeaderColumnIcon", feature = "UnityEngine+UIElements+Internal+MultiColumnHeaderColumnIcon")]
    class MultiColumnHeaderColumnIcon: crate::UnityEngine::UIElements::Image, fields_at = 0x2fb {
        fields {
            pub _isImageInline_k__BackingField: bool,
        }
        methods {
            ctor fn New();
            inst fn UpdateClassList();
            inst fn __ctor_b__5_0(evt: __il::Gc<crate::UnityEngine::UIElements::CustomStyleResolvedEvent>) = "<.ctor>b__5_0";
            inst fn _ctor() = ".ctor";
            inst fn get_isImageInline() -> bool;
            inst fn set_isImageInline(value: bool);
        }
    }
}
