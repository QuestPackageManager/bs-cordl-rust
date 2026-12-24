use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+IClippable")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "IClippable", feature = "UnityEngine+UI+IClippable")]
    interface IClippable, contract = IClippable_Methods {
        methods {
            virtual(3) fn Cull(clipRect: crate::UnityEngine::Rect, validRect: bool);
            virtual(1) fn RecalculateClipping();
            virtual(4) fn SetClipRect(value: crate::UnityEngine::Rect, validRect: bool);
            virtual(5) fn SetClipSoftness(clipSoftness: crate::UnityEngine::Vector2);
            virtual(0) fn get_gameObject() -> __il::Gc<crate::UnityEngine::GameObject>;
            virtual(2) fn get_rectTransform() -> __il::Gc<crate::UnityEngine::RectTransform>;
        }
    }
}
