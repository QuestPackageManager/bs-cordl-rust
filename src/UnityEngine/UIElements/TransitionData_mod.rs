use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+TransitionData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "TransitionData", feature = "UnityEngine+UIElements+TransitionData")]
    struct TransitionData {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::TransitionData>,
            crate::UnityEngine::UIElements::IStyleDataGroup_1<crate::UnityEngine::UIElements::TransitionData>,
        }
        fields {
            pub transitionDelay: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::TimeValue>>,
            pub transitionDuration: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::TimeValue>>,
            pub transitionProperty: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StylePropertyName>>,
            pub transitionTimingFunction: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::EasingFunction>>,
        }
        methods {
            inst fn Copy() -> crate::UnityEngine::UIElements::TransitionData;
            inst fn CopyFrom(other: __il::ByRefMut<crate::UnityEngine::UIElements::TransitionData>);
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_TransitionData0(other: crate::UnityEngine::UIElements::TransitionData) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::TransitionData, rhs: crate::UnityEngine::UIElements::TransitionData) -> bool;
        }
    }
}
