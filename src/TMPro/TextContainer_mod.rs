use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TextContainer")]
cordl_type! {
    #[il2cpp("TMPro", "TextContainer", feature = "TMPro+TextContainer")]
    class TextContainer: crate::UnityEngine::EventSystems::UIBehaviour, marker = UnityObject {
        fields {
            pub m_hasChanged: bool,
            pub m_pivot: crate::UnityEngine::Vector2,
            pub m_anchorPosition: crate::TMPro::TextContainerAnchors,
            pub m_rect: crate::UnityEngine::Rect,
            pub m_isDefaultWidth: bool,
            pub m_isDefaultHeight: bool,
            pub m_isAutoFitting: bool,
            pub m_corners: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub m_worldCorners: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub m_margins: crate::UnityEngine::Vector4,
            pub m_rectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_textMeshPro: __il::Gc<crate::TMPro::TextMeshPro>,
        }
        methods {
            virtual(4) fn Awake();
            inst fn GetAnchorPosition(pivot: crate::UnityEngine::Vector2) -> crate::TMPro::TextContainerAnchors;
            inst fn GetPivot(anchor: crate::TMPro::TextContainerAnchors) -> crate::UnityEngine::Vector2;
            ctor fn New();
            inst fn OnContainerChanged();
            virtual(7) fn OnDisable();
            virtual(5) fn OnEnable();
            virtual(10) fn OnRectTransformDimensionsChange();
            inst fn SetRect(_cordl_size: crate::UnityEngine::Vector2);
            inst fn UpdateCorners();
            inst fn _ctor() = ".ctor";
            inst fn get_anchorPosition() -> crate::TMPro::TextContainerAnchors;
            inst fn get_corners() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>;
            inst fn get_hasChanged() -> bool;
            inst fn get_height() -> f32;
            inst fn get_isAutoFitting() -> bool;
            inst fn get_isDefaultHeight() -> bool;
            inst fn get_isDefaultWidth() -> bool;
            inst fn get_margins() -> crate::UnityEngine::Vector4;
            inst fn get_pivot() -> crate::UnityEngine::Vector2;
            inst fn get_rect() -> crate::UnityEngine::Rect;
            inst fn get_rectTransform() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn get_size() -> crate::UnityEngine::Vector2;
            inst fn get_textMeshPro() -> __il::Gc<crate::TMPro::TextMeshPro>;
            inst fn get_width() -> f32;
            inst fn get_worldCorners() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>;
            inst fn set_anchorPosition(value: crate::TMPro::TextContainerAnchors);
            inst fn set_hasChanged(value: bool);
            inst fn set_height(value: f32);
            inst fn set_isAutoFitting(value: bool);
            inst fn set_margins(value: crate::UnityEngine::Vector4);
            inst fn set_pivot(value: crate::UnityEngine::Vector2);
            inst fn set_rect(value: crate::UnityEngine::Rect);
            inst fn set_size(value: crate::UnityEngine::Vector2);
            inst fn set_width(value: f32);
        }
    }
}
