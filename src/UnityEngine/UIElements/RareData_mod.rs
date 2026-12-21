use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+RareData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "RareData", feature = "UnityEngine+UIElements+RareData")]
    struct RareData {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::RareData>,
            crate::UnityEngine::UIElements::IStyleDataGroup_1<crate::UnityEngine::UIElements::RareData>,
        }
        fields {
            pub cursor: crate::UnityEngine::UIElements::Cursor,
            pub textOverflow: crate::UnityEngine::UIElements::TextOverflow,
            pub unityBackgroundImageTintColor: crate::UnityEngine::Color,
            pub unityOverflowClipBox: crate::UnityEngine::UIElements::OverflowClipBox,
            pub unitySliceBottom: i32,
            pub unitySliceLeft: i32,
            pub unitySliceRight: i32,
            pub unitySliceScale: f32,
            pub unitySliceTop: i32,
            pub unitySliceType: crate::UnityEngine::UIElements::SliceType,
            pub unityTextOverflowPosition: crate::UnityEngine::UIElements::TextOverflowPosition,
        }
        methods {
            inst fn Copy() -> crate::UnityEngine::UIElements::RareData;
            inst fn CopyFrom(other: __il::ByRefMut<crate::UnityEngine::UIElements::RareData>);
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_RareData0(other: crate::UnityEngine::UIElements::RareData) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::RareData, rhs: crate::UnityEngine::UIElements::RareData) -> bool;
        }
    }
}
