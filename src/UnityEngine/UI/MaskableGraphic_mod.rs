use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+MaskableGraphic")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "MaskableGraphic", feature = "UnityEngine+UI+MaskableGraphic")]
    class MaskableGraphic: crate::UnityEngine::UI::Graphic, fields_at = 0xa1, contract = MaskableGraphic_Methods, marker = UnityObject {
        implements {
            crate::UnityEngine::UI::IClippable,
            crate::UnityEngine::UI::IMaskable,
            crate::UnityEngine::UI::IMaterialModifier,
        }
        fields {
            pub m_ShouldRecalculateStencil: bool,
            pub m_MaskMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_ParentMask: __il::Gc<crate::UnityEngine::UI::RectMask2D>,
            pub m_Maskable: bool,
            pub m_IsMaskingGraphic: bool,
            pub m_IncludeForMasking: bool,
            pub m_OnCullStateChanged: __il::Gc<crate::UnityEngine::UI::MaskableGraphic_CullStateChangedEvent>,
            pub m_ShouldRecalculate: bool,
            pub m_StencilValue: i32,
            pub m_Corners: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UI+MaskableGraphic+CullStateChangedEvent")]
            pub CullStateChangedEvent = crate::UnityEngine::UI::MaskableGraphic_CullStateChangedEvent;
        }
        methods {
            virtual(59) fn Cull(clipRect: crate::UnityEngine::Rect, validRect: bool);
            virtual(58) fn GetModifiedMaterial(baseMaterial: __il::Gc<crate::UnityEngine::Material>) -> __il::Gc<crate::UnityEngine::Material>;
            ctor fn New();
            virtual(15) fn OnCanvasHierarchyChanged();
            virtual(7) fn OnDisable();
            virtual(5) fn OnEnable();
            virtual(12) fn OnTransformParentChanged();
            virtual(62) fn ParentMaskStateChanged();
            virtual(46) fn Raycast(sp: crate::UnityEngine::Vector2, eventCamera: __il::Gc<crate::UnityEngine::Camera>) -> bool;
            virtual(63) fn RecalculateClipping();
            virtual(64) fn RecalculateMasking();
            virtual(60) fn SetClipRect(clipRect: crate::UnityEngine::Rect, validRect: bool);
            virtual(61) fn SetClipSoftness(clipSoftness: crate::UnityEngine::Vector2);
            inst fn UnityEngine_UI_IClippable_get_gameObject() -> __il::Gc<crate::UnityEngine::GameObject> = "UnityEngine.UI.IClippable.get_gameObject";
            inst fn UpdateClipParent();
            inst fn UpdateCull(cull: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_isMaskingGraphic() -> bool;
            inst fn get_maskable() -> bool;
            inst fn get_onCullStateChanged() -> __il::Gc<crate::UnityEngine::UI::MaskableGraphic_CullStateChangedEvent>;
            inst fn get_rootCanvasRect() -> crate::UnityEngine::Rect;
            inst fn set_isMaskingGraphic(value: bool);
            inst fn set_maskable(value: bool);
            inst fn set_onCullStateChanged(value: __il::Gc<crate::UnityEngine::UI::MaskableGraphic_CullStateChangedEvent>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+MaskableGraphic+CullStateChangedEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "MaskableGraphic/CullStateChangedEvent", feature = "UnityEngine+UI+MaskableGraphic+CullStateChangedEvent")]
    class MaskableGraphic_CullStateChangedEvent: crate::UnityEngine::Events::UnityEvent_1<bool> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
