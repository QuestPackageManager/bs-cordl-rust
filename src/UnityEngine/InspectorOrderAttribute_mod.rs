use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InspectorOrderAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine", "InspectorOrderAttribute", feature = "UnityEngine+InspectorOrderAttribute")]
    class InspectorOrderAttribute: crate::UnityEngine::PropertyAttribute {
        fields {
            pub _m_inspectorSort_k__BackingField: crate::UnityEngine::InspectorSort,
            pub _m_sortDirection_k__BackingField: crate::UnityEngine::InspectorSortDirection,
        }
        methods {
            inst fn get_m_inspectorSort() -> crate::UnityEngine::InspectorSort;
            inst fn get_m_sortDirection() -> crate::UnityEngine::InspectorSortDirection;
        }
    }
}
