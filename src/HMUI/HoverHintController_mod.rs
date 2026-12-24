use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+HoverHintController")]
cordl_type! {
    #[il2cpp("HMUI", "HoverHintController", feature = "HMUI+HoverHintController")]
    class HoverHintController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _hoverHintPanel: __il::Gc<crate::HMUI::HoverHintPanel>,
            pub _isHiding: bool,
            pub _activeHints: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::HMUI::HoverHint>>>,
        }
        consts {
            kHideHintDelay: f32 = 0.3f32;
            kShowHintDelay: f32 = 0.6f32;
        }
        methods {
            inst fn Awake();
            static fn GetScreenTransformForHoverHint(hoverHint: __il::Gc<crate::HMUI::HoverHint>) -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn HandleHoverHintPanelPointerDidEnter();
            inst fn HandleHoverHintPanelPointerDidExit();
            inst fn HideHint(hoverHint: __il::Gc<crate::HMUI::HoverHint>);
            inst fn HideHintAfterDelay(delay: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn HideHintInstant(hoverHint: __il::Gc<crate::HMUI::HoverHint>);
            ctor fn New();
            inst fn OnApplicationFocus(hasFocus: bool);
            inst fn OnDestroy();
            inst fn RetargetPanelOrHideAfterDelay();
            inst fn SetHintPanelHoverable(isHoverable: bool);
            inst fn SetupAndShowHintPanel(hoverHint: __il::Gc<crate::HMUI::HoverHint>);
            inst fn ShowHint(hoverHint: __il::Gc<crate::HMUI::HoverHint>);
            inst fn ShowHintAfterDelay(hoverHint: __il::Gc<crate::HMUI::HoverHint>, delay: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn ShowHintInternal(hoverHint: __il::Gc<crate::HMUI::HoverHint>);
            inst fn _ctor() = ".ctor";
        }
    }
}
