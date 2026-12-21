use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+RaycastResult")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "RaycastResult", feature = "UnityEngine+EventSystems+RaycastResult")]
    struct RaycastResult {
        fields {
            pub m_GameObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub _cordl_module: __il::Gc<crate::UnityEngine::EventSystems::BaseRaycaster>,
            pub distance: f32,
            pub index: f32,
            pub depth: i32,
            pub sortingGroupID: i32,
            pub sortingGroupOrder: i32,
            pub sortingLayer: i32,
            pub sortingOrder: i32,
            pub origin: crate::UnityEngine::Vector3,
            pub worldPosition: crate::UnityEngine::Vector3,
            pub worldNormal: crate::UnityEngine::Vector3,
            pub screenPosition: crate::UnityEngine::Vector2,
            pub displayIndex: i32,
            pub document: __il::Gc<crate::UnityEngine::UIElements::UIDocument>,
            pub element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        }
        methods {
            inst fn Clear();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_gameObject() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_isValid() -> bool;
            inst fn set_gameObject(value: __il::Gc<crate::UnityEngine::GameObject>);
        }
    }
}
