use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleValueHandle")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleValueHandle", feature = "UnityEngine+UIElements+StyleValueHandle")]
    struct StyleValueHandle {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::StyleValueHandle>,
        }
        fields {
            pub m_ValueType: crate::UnityEngine::UIElements::StyleValueType,
            pub valueIndex: i32,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_StyleValueHandle0(other: crate::UnityEngine::UIElements::StyleValueHandle) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn IsVarFunction() -> bool;
            inst fn _ctor(valueIndex: i32, valueType: crate::UnityEngine::UIElements::StyleValueType) = ".ctor";
            inst fn get_valueType() -> crate::UnityEngine::UIElements::StyleValueType;
            inst fn set_valueType(value: crate::UnityEngine::UIElements::StyleValueType);
        }
    }
}
