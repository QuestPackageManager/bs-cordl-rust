use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EulaViewController")]
cordl_type! {
    #[il2cpp("", "EulaViewController", feature = "EulaViewController")]
    class EulaViewController: crate::GlobalNamespace::CompletableViewController_1<crate::GlobalNamespace::EulaViewController_ButtonType>, marker = UnityObject {
        fields {
            pub _agreeButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _doNotAgreeButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _continueButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _disabledButtonDelay: f32,
            pub _disableButtonsProgress: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _textPageScrollView: __il::Gc<crate::HMUI::TextPageScrollView>,
            pub _eulaLocalizedTextAsset: __il::Gc<crate::GlobalNamespace::LocalizedTextAsset>,
            pub _updateNoticeLocalizationKey: __il::Gc<__il::Il2CppString>,
            pub _coroutineStarter: __il::Gc<crate::GlobalNamespace::ICoroutineStarter>,
            pub _showUpdate: bool,
            pub _showOnlyContinueButton: bool,
            pub _buttonsCoroutine: __il::Gc<crate::UnityEngine::Coroutine>,
        }
        types {
            #[cfg(feature = "EulaViewController+ButtonType")]
            pub ButtonType = crate::GlobalNamespace::EulaViewController_ButtonType;
        }
        methods {
            inst fn Awake();
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn EnableButtonsCoroutine(delay: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn Init(showUpdate: bool, showOnlyContinueButton: bool);
            ctor fn New();
            inst fn _DidActivate_b__14_0() = "<DidActivate>b__14_0";
            inst fn _DidActivate_b__14_1() = "<DidActivate>b__14_1";
            inst fn _DidActivate_b__14_2() = "<DidActivate>b__14_2";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_EulaViewController+ButtonType")]
cordl_type! {
    #[il2cpp("", "EulaViewController/ButtonType")]
    enum EulaViewController_ButtonType: i32 {
        Agree = 0i32,
        DoNotAgree = 1i32,
    }
}
