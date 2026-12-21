use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ToggleButtonGroupState")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ToggleButtonGroupState", feature = "UnityEngine+UIElements+ToggleButtonGroupState")]
    struct ToggleButtonGroupState {
        implements {
            crate::System::IComparable_1<crate::UnityEngine::UIElements::ToggleButtonGroupState>,
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::ToggleButtonGroupState>,
        }
        fields {
            pub m_Data: u64,
            pub m_Length: i32,
        }
        methods {
            inst fn CompareTo(other: crate::UnityEngine::UIElements::ToggleButtonGroupState) -> i32;
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_ToggleButtonGroupState0(other: crate::UnityEngine::UIElements::ToggleButtonGroupState) -> bool = "Equals";
            inst fn GetActiveOptions(activeOptionsIndices: crate::System::Span_1<i32>) -> crate::System::Span_1<i32>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn ResetAllOptions();
            inst fn ResetOptions(startingIndex: i32);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(optionsBitMask: u64, length: i32) = ".ctor";
            inst fn get_Item(index: i32) -> bool;
            inst fn get_data() -> u64;
            inst fn get_length() -> i32;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::ToggleButtonGroupState, rhs: crate::UnityEngine::UIElements::ToggleButtonGroupState) -> bool;
            static fn op_Inequality(lhs: crate::UnityEngine::UIElements::ToggleButtonGroupState, rhs: crate::UnityEngine::UIElements::ToggleButtonGroupState) -> bool;
            inst fn set_Item(index: i32, value: bool);
            inst fn set_length(value: i32);
        }
    }
}
