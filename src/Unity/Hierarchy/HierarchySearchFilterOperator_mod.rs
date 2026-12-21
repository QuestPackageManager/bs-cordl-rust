use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Hierarchy+HierarchySearchFilterOperator")]
cordl_type! {
    #[il2cpp("Unity.Hierarchy", "HierarchySearchFilterOperator")]
    enum HierarchySearchFilterOperator: i32 {
        Contains = 1i32,
        Equal = 0i32,
        Greater = 2i32,
        GreaterOrEqual = 3i32,
        Lesser = 4i32,
        LesserOrEqual = 5i32,
        Not = 7i32,
        NotEqual = 6i32,
    }
}
