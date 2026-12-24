use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutNode")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutNode", feature = "UnityEngine+UIElements+Layout+LayoutNode")]
    struct LayoutNode {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::Layout::LayoutNode>,
        }
        fields {
            pub m_Access: crate::UnityEngine::UIElements::Layout::LayoutDataAccess,
            pub m_Handle: crate::UnityEngine::UIElements::Layout::LayoutHandle,
        }
        consts {
            k_DefaultChildCapacity: i32 = 4i32;
        }
        methods {
            inst fn CalculateLayout(width: f32, height: f32);
            inst fn Clear();
            inst fn CopyFromComputedStyle(style: crate::UnityEngine::UIElements::ComputedStyle);
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_LayoutNode0(other: crate::UnityEngine::UIElements::Layout::LayoutNode) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetLayoutPosition() -> crate::UnityEngine::Vector2;
            inst fn GetLayoutRect() -> crate::UnityEngine::Rect;
            inst fn GetLayoutSize() -> crate::UnityEngine::Vector2;
            inst fn GetLayoutValue(buffer: __il::Gc<__il::Il2CppObject>, edge: crate::UnityEngine::UIElements::Layout::LayoutEdge) -> f32;
            inst fn GetOwner() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn Insert(index: i32, child: crate::UnityEngine::UIElements::Layout::LayoutNode);
            inst fn MarkDirty();
            inst fn MarkLayoutSeen();
            inst fn RemoveAt(index: i32);
            inst fn SetOwner(func: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn SetStyleEdgeMargin(edge: crate::UnityEngine::UIElements::Layout::LayoutEdge, value: crate::UnityEngine::UIElements::Layout::LayoutValue);
            inst fn SetStyleEdgePadding(edge: crate::UnityEngine::UIElements::Layout::LayoutEdge, value: crate::UnityEngine::UIElements::Layout::LayoutValue);
            inst fn SetStyleEdgePosition(edge: crate::UnityEngine::UIElements::Layout::LayoutEdge, value: crate::UnityEngine::UIElements::Layout::LayoutValue);
            inst fn SetStyleValue(currentValue: __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutValue>, newValue: crate::UnityEngine::UIElements::Layout::LayoutValue);
            inst fn SetStyleValueAuto(currentValue: __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutValue>);
            inst fn SetStyleValuePercent(currentValue: __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutValue>, newValue: crate::UnityEngine::UIElements::Layout::LayoutValue);
            inst fn SetStyleValuePoint(currentValue: __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutValue>, newValue: crate::UnityEngine::UIElements::Layout::LayoutValue);
            inst fn SetStyleValueUnit(currentValue: __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutValue>, newValue: crate::UnityEngine::UIElements::Layout::LayoutValue);
            inst fn SetValue(currentValue: __il::ByRefMut<f32>, newValue: f32);
            inst fn SoftReset();
            inst fn StyleEdgeSetAuto(value: __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutValue>);
            inst fn StyleEdgeSetPercent(value: __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutValue>, newValue: f32);
            inst fn StyleEdgeSetPoint(value: __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutValue>, newValue: f32);
            inst fn _ctor(access: crate::UnityEngine::UIElements::Layout::LayoutDataAccess, handle: crate::UnityEngine::UIElements::Layout::LayoutHandle) = ".ctor";
            inst fn get_Cache() -> crate::UnityEngine::UIElements::Layout::LayoutCacheData as __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutCacheData>;
            inst fn get_Children() -> crate::UnityEngine::UIElements::Layout::LayoutList_1<crate::UnityEngine::UIElements::Layout::LayoutHandle>;
            inst fn get_ComputedFlexBasis() -> f32;
            inst fn get_Config() -> crate::UnityEngine::UIElements::Layout::LayoutConfig;
            inst fn get_Count() -> i32;
            inst fn get_Handle() -> crate::UnityEngine::UIElements::Layout::LayoutHandle;
            inst fn get_HasNewLayout() -> bool;
            inst fn get_IsDirty() -> bool;
            inst fn get_IsUndefined() -> bool;
            inst fn get_Layout() -> crate::UnityEngine::UIElements::Layout::LayoutComputedData as __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutComputedData>;
            inst fn get_LayoutBorderBottom() -> f32;
            inst fn get_LayoutBorderLeft() -> f32;
            inst fn get_LayoutBorderRight() -> f32;
            inst fn get_LayoutBorderTop() -> f32;
            inst fn get_LayoutBottom() -> f32;
            inst fn get_LayoutHeight() -> f32;
            inst fn get_LayoutMarginBottom() -> f32;
            inst fn get_LayoutMarginLeft() -> f32;
            inst fn get_LayoutMarginRight() -> f32;
            inst fn get_LayoutMarginTop() -> f32;
            inst fn get_LayoutPaddingBottom() -> f32;
            inst fn get_LayoutPaddingLeft() -> f32;
            inst fn get_LayoutPaddingRight() -> f32;
            inst fn get_LayoutPaddingTop() -> f32;
            inst fn get_LayoutRight() -> f32;
            inst fn get_LayoutWidth() -> f32;
            inst fn get_LayoutX() -> f32;
            inst fn get_LayoutY() -> f32;
            inst fn get_Parent() -> crate::UnityEngine::UIElements::Layout::LayoutNode;
            inst fn get_Style() -> crate::UnityEngine::UIElements::Layout::LayoutStyleData as __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutStyleData>;
            static fn get_Undefined() -> crate::UnityEngine::UIElements::Layout::LayoutNode;
            inst fn get_UsesMeasure() -> bool;
            static fn op_Equality(lhs: crate::UnityEngine::UIElements::Layout::LayoutNode, rhs: crate::UnityEngine::UIElements::Layout::LayoutNode) -> bool;
            static fn op_Inequality(lhs: crate::UnityEngine::UIElements::Layout::LayoutNode, rhs: crate::UnityEngine::UIElements::Layout::LayoutNode) -> bool;
            inst fn set_AlignContent(value: crate::UnityEngine::UIElements::Layout::LayoutAlign);
            inst fn set_AlignItems(value: crate::UnityEngine::UIElements::Layout::LayoutAlign);
            inst fn set_AlignSelf(value: crate::UnityEngine::UIElements::Layout::LayoutAlign);
            inst fn set_AspectRatio(value: f32);
            inst fn set_BorderBottomWidth(value: f32);
            inst fn set_BorderLeftWidth(value: f32);
            inst fn set_BorderRightWidth(value: f32);
            inst fn set_BorderTopWidth(value: f32);
            inst fn set_Bottom(value: crate::UnityEngine::UIElements::Layout::LayoutValue);
            inst fn set_Config(value: crate::UnityEngine::UIElements::Layout::LayoutConfig);
            inst fn set_Display(value: crate::UnityEngine::UIElements::Layout::LayoutDisplay);
            inst fn set_FlexBasis(value: crate::UnityEngine::UIElements::Layout::LayoutValue);
            inst fn set_FlexDirection(value: crate::UnityEngine::UIElements::Layout::LayoutFlexDirection);
            inst fn set_FlexGrow(value: f32);
            inst fn set_FlexShrink(value: f32);
            inst fn set_HasNewLayout(value: bool);
            inst fn set_Height(value: crate::UnityEngine::UIElements::Layout::LayoutValue);
            inst fn set_IsDirty(value: bool);
            inst fn set_JustifyContent(value: crate::UnityEngine::UIElements::Layout::LayoutJustify);
            inst fn set_Left(value: crate::UnityEngine::UIElements::Layout::LayoutValue);
            inst fn set_MarginBottom(value: crate::UnityEngine::UIElements::Layout::LayoutValue);
            inst fn set_MarginLeft(value: crate::UnityEngine::UIElements::Layout::LayoutValue);
            inst fn set_MarginRight(value: crate::UnityEngine::UIElements::Layout::LayoutValue);
            inst fn set_MarginTop(value: crate::UnityEngine::UIElements::Layout::LayoutValue);
            inst fn set_MaxHeight(value: crate::UnityEngine::UIElements::Layout::LayoutValue);
            inst fn set_MaxWidth(value: crate::UnityEngine::UIElements::Layout::LayoutValue);
            inst fn set_MinHeight(value: crate::UnityEngine::UIElements::Layout::LayoutValue);
            inst fn set_MinWidth(value: crate::UnityEngine::UIElements::Layout::LayoutValue);
            inst fn set_Overflow(value: crate::UnityEngine::UIElements::Layout::LayoutOverflow);
            inst fn set_PaddingBottom(value: crate::UnityEngine::UIElements::Layout::LayoutValue);
            inst fn set_PaddingLeft(value: crate::UnityEngine::UIElements::Layout::LayoutValue);
            inst fn set_PaddingRight(value: crate::UnityEngine::UIElements::Layout::LayoutValue);
            inst fn set_PaddingTop(value: crate::UnityEngine::UIElements::Layout::LayoutValue);
            inst fn set_Parent(value: crate::UnityEngine::UIElements::Layout::LayoutNode);
            inst fn set_PositionType(value: crate::UnityEngine::UIElements::Layout::LayoutPositionType);
            inst fn set_Right(value: crate::UnityEngine::UIElements::Layout::LayoutValue);
            inst fn set_Top(value: crate::UnityEngine::UIElements::Layout::LayoutValue);
            inst fn set_UsesMeasure(value: bool);
            inst fn set_Width(value: crate::UnityEngine::UIElements::Layout::LayoutValue);
            inst fn set_Wrap(value: crate::UnityEngine::UIElements::Layout::LayoutWrap);
        }
    }
}
