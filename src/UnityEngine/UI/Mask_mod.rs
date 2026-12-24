use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+Mask")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Mask", feature = "UnityEngine+UI+Mask")]
    class Mask: crate::UnityEngine::EventSystems::UIBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::ICanvasRaycastFilter,
            crate::UnityEngine::UI::IMaterialModifier,
        }
        fields {
            pub m_RectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_ShowMaskGraphic: bool,
            pub m_Graphic: __il::Gc<crate::UnityEngine::UI::Graphic>,
            pub m_MaskMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_UnmaskMaterial: __il::Gc<crate::UnityEngine::Material>,
        }
        methods {
            virtual(22) fn GetModifiedMaterial(baseMaterial: __il::Gc<crate::UnityEngine::Material>) -> __il::Gc<crate::UnityEngine::Material>;
            virtual(21) fn IsRaycastLocationValid(sp: crate::UnityEngine::Vector2, eventCamera: __il::Gc<crate::UnityEngine::Camera>) -> bool;
            virtual(19) fn MaskEnabled() -> bool;
            ctor fn New();
            virtual(7) fn OnDisable();
            virtual(5) fn OnEnable();
            virtual(20) fn OnSiblingGraphicEnabledDisabled();
            inst fn _ctor() = ".ctor";
            inst fn get_graphic() -> __il::Gc<crate::UnityEngine::UI::Graphic>;
            inst fn get_rectTransform() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn get_showMaskGraphic() -> bool;
            inst fn set_showMaskGraphic(value: bool);
        }
    }
}
