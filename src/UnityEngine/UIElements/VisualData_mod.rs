use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualData", feature = "UnityEngine+UIElements+VisualData")]
    struct VisualData {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::VisualData>,
            crate::UnityEngine::UIElements::IStyleDataGroup_1<crate::UnityEngine::UIElements::VisualData>,
        }
        fields {
            pub backgroundColor: crate::UnityEngine::Color,
            pub backgroundImage: crate::UnityEngine::UIElements::Background,
            pub backgroundPositionX: crate::UnityEngine::UIElements::BackgroundPosition,
            pub backgroundPositionY: crate::UnityEngine::UIElements::BackgroundPosition,
            pub backgroundRepeat: crate::UnityEngine::UIElements::BackgroundRepeat,
            pub backgroundSize: crate::UnityEngine::UIElements::BackgroundSize,
            pub borderBottomColor: crate::UnityEngine::Color,
            pub borderBottomLeftRadius: crate::UnityEngine::UIElements::Length,
            pub borderBottomRightRadius: crate::UnityEngine::UIElements::Length,
            pub borderLeftColor: crate::UnityEngine::Color,
            pub borderRightColor: crate::UnityEngine::Color,
            pub borderTopColor: crate::UnityEngine::Color,
            pub borderTopLeftRadius: crate::UnityEngine::UIElements::Length,
            pub borderTopRightRadius: crate::UnityEngine::UIElements::Length,
            pub filter: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FilterFunction>>,
            pub opacity: f32,
            pub overflow: crate::UnityEngine::UIElements::OverflowInternal,
        }
        methods {
            inst fn Copy() -> crate::UnityEngine::UIElements::VisualData;
            inst fn CopyFrom(other: __il::ByRefMut<crate::UnityEngine::UIElements::VisualData>);
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_VisualData0(other: crate::UnityEngine::UIElements::VisualData) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::VisualData, rhs: crate::UnityEngine::UIElements::VisualData) -> bool;
        }
    }
}
