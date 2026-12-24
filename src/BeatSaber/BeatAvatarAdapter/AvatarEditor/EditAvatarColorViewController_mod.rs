use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_BeatSaber+BeatAvatarAdapter+AvatarEditor+EditAvatarColorViewController"
)]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarAdapter.AvatarEditor", "EditAvatarColorViewController", feature = "BeatSaber+BeatAvatarAdapter+AvatarEditor+EditAvatarColorViewController")]
    class EditAvatarColorViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _hsvPanelController: __il::Gc<crate::GlobalNamespace::HSVPanelController>,
            pub _previousColorPanelController: __il::Gc<crate::GlobalNamespace::PreviousColorPanelController>,
            pub _cancelButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _applyButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub didChangeColorEvent: __il::Gc<crate::System::Action_1<crate::UnityEngine::Color>>,
            pub didFinishEvent: __il::Gc<crate::System::Action_1<bool>>,
            pub _colorCallback: __il::Gc<crate::System::Action_1<crate::UnityEngine::Color>>,
            pub _initialColor: crate::UnityEngine::Color,
            pub _colorChanged: bool,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
        }
        methods {
            inst fn ChangeColor(color: crate::UnityEngine::Color);
            inst fn HandleApplyButtonWasPressed();
            inst fn HandleCancelButtonWasPressed();
            inst fn HandleHSVPanelControllerColorDidChange(color: crate::UnityEngine::Color, colorChangeUIEventType: crate::GlobalNamespace::ColorChangeUIEventType);
            inst fn HandlePreviousColorPanelControllerColorWasSelected(color: crate::UnityEngine::Color);
            ctor fn New();
            virtual(4) fn OnDestroy();
            inst fn SetColor(color: crate::UnityEngine::Color);
            inst fn SetColorCallback(colorCallback: __il::Gc<crate::System::Action_1<crate::UnityEngine::Color>>);
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn add_didChangeColorEvent(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::Color>>);
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_1<bool>>);
            inst fn get_color() -> crate::UnityEngine::Color;
            inst fn remove_didChangeColorEvent(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::Color>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_1<bool>>);
        }
    }
}
