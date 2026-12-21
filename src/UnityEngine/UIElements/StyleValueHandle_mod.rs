use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleValueHandle")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleValueHandle", feature = "UnityEngine+UIElements+StyleValueHandle")]
    struct StyleValueHandle {
        fields {
            pub m_ValueType: crate::UnityEngine::UIElements::StyleValueType,
            pub valueIndex: i32,
        }
        methods {
            inst fn get_valueType() -> crate::UnityEngine::UIElements::StyleValueType;
            inst fn set_valueType(value: crate::UnityEngine::UIElements::StyleValueType);
        }
    }
}
