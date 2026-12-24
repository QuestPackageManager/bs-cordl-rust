use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+GridLayoutGroup")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "GridLayoutGroup", feature = "UnityEngine+UI+GridLayoutGroup")]
    class GridLayoutGroup: crate::UnityEngine::UI::LayoutGroup, marker = UnityObject {
        fields {
            pub m_StartCorner: crate::UnityEngine::UI::GridLayoutGroup_Corner,
            pub m_StartAxis: crate::UnityEngine::UI::GridLayoutGroup_Axis,
            pub m_CellSize: crate::UnityEngine::Vector2,
            pub m_Spacing: crate::UnityEngine::Vector2,
            pub m_Constraint: crate::UnityEngine::UI::GridLayoutGroup_Constraint,
            pub m_ConstraintCount: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+UI+GridLayoutGroup+Axis")]
            pub Axis = crate::UnityEngine::UI::GridLayoutGroup_Axis;
            #[cfg(feature = "UnityEngine+UI+GridLayoutGroup+Constraint")]
            pub Constraint = crate::UnityEngine::UI::GridLayoutGroup_Constraint;
            #[cfg(feature = "UnityEngine+UI+GridLayoutGroup+Corner")]
            pub Corner = crate::UnityEngine::UI::GridLayoutGroup_Corner;
        }
        methods {
            virtual(28) fn CalculateLayoutInputHorizontal();
            virtual(29) fn CalculateLayoutInputVertical();
            ctor fn New();
            inst fn SetCellsAlongAxis(axis: i32);
            virtual(37) fn SetLayoutHorizontal();
            virtual(38) fn SetLayoutVertical();
            inst fn _ctor() = ".ctor";
            inst fn get_cellSize() -> crate::UnityEngine::Vector2;
            inst fn get_constraint() -> crate::UnityEngine::UI::GridLayoutGroup_Constraint;
            inst fn get_constraintCount() -> i32;
            inst fn get_spacing() -> crate::UnityEngine::Vector2;
            inst fn get_startAxis() -> crate::UnityEngine::UI::GridLayoutGroup_Axis;
            inst fn get_startCorner() -> crate::UnityEngine::UI::GridLayoutGroup_Corner;
            inst fn set_cellSize(value: crate::UnityEngine::Vector2);
            inst fn set_constraint(value: crate::UnityEngine::UI::GridLayoutGroup_Constraint);
            inst fn set_constraintCount(value: i32);
            inst fn set_spacing(value: crate::UnityEngine::Vector2);
            inst fn set_startAxis(value: crate::UnityEngine::UI::GridLayoutGroup_Axis);
            inst fn set_startCorner(value: crate::UnityEngine::UI::GridLayoutGroup_Corner);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+GridLayoutGroup+Axis")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "GridLayoutGroup/Axis")]
    enum GridLayoutGroup_Axis: i32 {
        Horizontal = 0i32,
        Vertical = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+GridLayoutGroup+Constraint")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "GridLayoutGroup/Constraint")]
    enum GridLayoutGroup_Constraint: i32 {
        FixedColumnCount = 1i32,
        FixedRowCount = 2i32,
        Flexible = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+GridLayoutGroup+Corner")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "GridLayoutGroup/Corner")]
    enum GridLayoutGroup_Corner: i32 {
        LowerLeft = 2i32,
        LowerRight = 3i32,
        UpperLeft = 0i32,
        UpperRight = 1i32,
    }
}
