use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_BeatSaber+BeatAvatarAdapter+AvatarEditor+BeatAvatarEditorViewController"
)]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarAdapter.AvatarEditor", "BeatAvatarEditorViewController", feature = "BeatSaber+BeatAvatarAdapter+AvatarEditor+BeatAvatarEditorViewController")]
    class BeatAvatarEditorViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _skinColorValuePicker: __il::Gc<crate::GlobalNamespace::NamedColorListController>,
            pub _headTopValuePicker: __il::Gc<crate::GlobalNamespace::NamedIntListController>,
            pub _eyesValuePicker: __il::Gc<crate::GlobalNamespace::NamedIntListController>,
            pub _handsValuePicker: __il::Gc<crate::GlobalNamespace::NamedIntListController>,
            pub _clothesValuePicker: __il::Gc<crate::GlobalNamespace::NamedIntListController>,
            pub _headTopPrimaryColorButtonController: __il::Gc<crate::GlobalNamespace::ColorPickerButtonController>,
            pub _headTopSecondaryColorButtonController: __il::Gc<crate::GlobalNamespace::ColorPickerButtonController>,
            pub _handsColorButtonController: __il::Gc<crate::GlobalNamespace::ColorPickerButtonController>,
            pub _clothesColorButtonControllerPrimary: __il::Gc<crate::GlobalNamespace::ColorPickerButtonController>,
            pub _clothesColorButtonControllerSecondary: __il::Gc<crate::GlobalNamespace::ColorPickerButtonController>,
            pub _clothesColorButtonControllerDetail: __il::Gc<crate::GlobalNamespace::ColorPickerButtonController>,
            pub _randomizeAllButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _undoButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _redoButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _applyButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _cancelButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _applyButtonText: __il::Gc<crate::HMUI::CurvedTextMeshPro>,
            pub _eyesPreviewImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _avatarPartsModel: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarPartsModel>,
            pub _avatarDataModel: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarDataModel>,
            pub didRequestColorChangeEvent: __il::Gc<crate::System::Action_4<__il::Gc<crate::System::Action_1<crate::UnityEngine::Color>>, crate::UnityEngine::Color, crate::BeatSaber::BeatAvatarSDK::AvatarPart, i32>>,
            pub randomizeAllButtonWasPressedEvent: __il::Gc<crate::System::Action>,
            pub didChangedAvatarPartEvent: __il::Gc<crate::System::Action_1<crate::BeatSaber::BeatAvatarSDK::AvatarPart>>,
            pub cancelButtonWasPressedEvent: __il::Gc<crate::System::Action>,
            pub okButtonWasPressedEvent: __il::Gc<crate::System::Action>,
            pub _avatarEditHistory: __il::Gc<crate::BeatSaber::BeatAvatarAdapter::AvatarEditor::AvatarEditHistory>,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
            pub _intPickerBinder: __il::Gc<crate::HMUI::ValueChangedBinder_1<i32>>,
        }
        methods {
            inst fn CreateColorValuePairsForAvatarPartCollection(colors: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::BeatAvatarSDK::SkinColorSO>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::NamedColorListController_ColorValuePair>>>;
            static fn CreateTextValuePairsForAvatarPartCollection<T>(partCollection: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarPartCollection_1<T>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::NamedIntListController_TextValuePair>>>;
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            inst fn EyesValuePickerHasChanged(eyesId: __il::Gc<__il::Il2CppString>);
            inst fn HandleApplyButtonWasPressed();
            inst fn HandleCancelButtonWasPressed();
            inst fn HandleRandomizeAllButtonWasPressed();
            inst fn HandleRandomizeColorsButtonWasPressed();
            inst fn HandleRandomizeModelsButtonWasPressed();
            inst fn HandleRedoButtonWasPressed();
            inst fn HandleSkinColorDidChanged(value: i32);
            inst fn HandleUndoButtonWasPressed();
            inst fn InitHistory();
            ctor fn New();
            inst fn OneTimeInitialize();
            inst fn RefreshUi();
            inst fn ReportAllChangedAndUpdate();
            inst fn SaveColorChange(avatarEditPart: crate::BeatSaber::BeatAvatarSDK::AvatarPart);
            inst fn Setup(showAsCreateView: bool);
            inst fn SetupColorButton(button: __il::Gc<crate::UnityEngine::UI::Button>, colorSetter: __il::Gc<crate::System::Action_1<crate::UnityEngine::Color>>, currentColorGetter: __il::Gc<crate::System::Func_1<crate::UnityEngine::Color>>, avatarEditPart: crate::BeatSaber::BeatAvatarSDK::AvatarPart, uvSegment: i32);
            inst fn SetupValuePicker<T>(partCollection: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarPartCollection_1<T>>, valuePicker: __il::Gc<crate::GlobalNamespace::NamedIntListController>, setIdAction: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>, avatarEditPart: crate::BeatSaber::BeatAvatarSDK::AvatarPart);
            inst fn Update();
            inst fn UpdateButtons();
            inst fn _OneTimeInitialize_b__42_0(color: crate::UnityEngine::Color) = "<OneTimeInitialize>b__42_0";
            inst fn _OneTimeInitialize_b__42_1() -> crate::UnityEngine::Color = "<OneTimeInitialize>b__42_1";
            inst fn _OneTimeInitialize_b__42_10(color: crate::UnityEngine::Color) = "<OneTimeInitialize>b__42_10";
            inst fn _OneTimeInitialize_b__42_11() -> crate::UnityEngine::Color = "<OneTimeInitialize>b__42_11";
            inst fn _OneTimeInitialize_b__42_12(s: __il::Gc<__il::Il2CppString>) = "<OneTimeInitialize>b__42_12";
            inst fn _OneTimeInitialize_b__42_13(s: __il::Gc<__il::Il2CppString>) = "<OneTimeInitialize>b__42_13";
            inst fn _OneTimeInitialize_b__42_14(s: __il::Gc<__il::Il2CppString>) = "<OneTimeInitialize>b__42_14";
            inst fn _OneTimeInitialize_b__42_2(color: crate::UnityEngine::Color) = "<OneTimeInitialize>b__42_2";
            inst fn _OneTimeInitialize_b__42_3() -> crate::UnityEngine::Color = "<OneTimeInitialize>b__42_3";
            inst fn _OneTimeInitialize_b__42_4(color: crate::UnityEngine::Color) = "<OneTimeInitialize>b__42_4";
            inst fn _OneTimeInitialize_b__42_5() -> crate::UnityEngine::Color = "<OneTimeInitialize>b__42_5";
            inst fn _OneTimeInitialize_b__42_6(color: crate::UnityEngine::Color) = "<OneTimeInitialize>b__42_6";
            inst fn _OneTimeInitialize_b__42_7() -> crate::UnityEngine::Color = "<OneTimeInitialize>b__42_7";
            inst fn _OneTimeInitialize_b__42_8(color: crate::UnityEngine::Color) = "<OneTimeInitialize>b__42_8";
            inst fn _OneTimeInitialize_b__42_9() -> crate::UnityEngine::Color = "<OneTimeInitialize>b__42_9";
            inst fn _ctor() = ".ctor";
            inst fn add_cancelButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_didChangedAvatarPartEvent(value: __il::Gc<crate::System::Action_1<crate::BeatSaber::BeatAvatarSDK::AvatarPart>>);
            inst fn add_didRequestColorChangeEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<crate::System::Action_1<crate::UnityEngine::Color>>, crate::UnityEngine::Color, crate::BeatSaber::BeatAvatarSDK::AvatarPart, i32>>);
            inst fn add_okButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_randomizeAllButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_cancelButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didChangedAvatarPartEvent(value: __il::Gc<crate::System::Action_1<crate::BeatSaber::BeatAvatarSDK::AvatarPart>>);
            inst fn remove_didRequestColorChangeEvent(value: __il::Gc<crate::System::Action_4<__il::Gc<crate::System::Action_1<crate::UnityEngine::Color>>, crate::UnityEngine::Color, crate::BeatSaber::BeatAvatarSDK::AvatarPart, i32>>);
            inst fn remove_okButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_randomizeAllButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
