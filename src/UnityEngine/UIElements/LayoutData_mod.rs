use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+LayoutData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "LayoutData", feature = "UnityEngine+UIElements+LayoutData")]
    struct LayoutData {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::LayoutData>,
            crate::UnityEngine::UIElements::IStyleDataGroup_1<crate::UnityEngine::UIElements::LayoutData>,
        }
        fields {
            pub alignContent: crate::UnityEngine::UIElements::Align,
            pub alignItems: crate::UnityEngine::UIElements::Align,
            pub alignSelf: crate::UnityEngine::UIElements::Align,
            pub aspectRatio: crate::UnityEngine::UIElements::Ratio,
            pub borderBottomWidth: f32,
            pub borderLeftWidth: f32,
            pub borderRightWidth: f32,
            pub borderTopWidth: f32,
            pub bottom: crate::UnityEngine::UIElements::Length,
            pub display: crate::UnityEngine::UIElements::DisplayStyle,
            pub flexBasis: crate::UnityEngine::UIElements::Length,
            pub flexDirection: crate::UnityEngine::UIElements::FlexDirection,
            pub flexGrow: f32,
            pub flexShrink: f32,
            pub flexWrap: crate::UnityEngine::UIElements::Wrap,
            pub height: crate::UnityEngine::UIElements::Length,
            pub justifyContent: crate::UnityEngine::UIElements::Justify,
            pub left: crate::UnityEngine::UIElements::Length,
            pub marginBottom: crate::UnityEngine::UIElements::Length,
            pub marginLeft: crate::UnityEngine::UIElements::Length,
            pub marginRight: crate::UnityEngine::UIElements::Length,
            pub marginTop: crate::UnityEngine::UIElements::Length,
            pub maxHeight: crate::UnityEngine::UIElements::Length,
            pub maxWidth: crate::UnityEngine::UIElements::Length,
            pub minHeight: crate::UnityEngine::UIElements::Length,
            pub minWidth: crate::UnityEngine::UIElements::Length,
            pub paddingBottom: crate::UnityEngine::UIElements::Length,
            pub paddingLeft: crate::UnityEngine::UIElements::Length,
            pub paddingRight: crate::UnityEngine::UIElements::Length,
            pub paddingTop: crate::UnityEngine::UIElements::Length,
            pub position: crate::UnityEngine::UIElements::Position,
            pub right: crate::UnityEngine::UIElements::Length,
            pub top: crate::UnityEngine::UIElements::Length,
            pub width: crate::UnityEngine::UIElements::Length,
        }
        methods {
            inst fn Copy() -> crate::UnityEngine::UIElements::LayoutData;
            inst fn CopyFrom(other: __il::ByRefMut<crate::UnityEngine::UIElements::LayoutData>);
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_LayoutData0(other: crate::UnityEngine::UIElements::LayoutData) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::LayoutData, rhs: crate::UnityEngine::UIElements::LayoutData) -> bool;
        }
    }
}
