use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnterPlayerGuestNameViewController")]
cordl_type! {
    #[il2cpp("", "EnterPlayerGuestNameViewController", feature = "EnterPlayerGuestNameViewController")]
    class EnterPlayerGuestNameViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _playerNameWasEnteredSignal: __il::Gc<crate::GlobalNamespace::StringSignal>,
            pub _uiKeyboard: __il::Gc<crate::HMUI::UIKeyboard>,
            pub _nameInputFieldView: __il::Gc<crate::HMUI::InputFieldView>,
            pub _guestNameButtonsListItemsList: __il::Gc<crate::GlobalNamespace::GuestNameButtonsListItemsList>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _didFinishCallback: __il::Gc<crate::GlobalNamespace::EnterPlayerGuestNameViewController_FinishDelegate>,
        }
        consts {
            kMaxPlayerNameCompoundLength: i32 = 40i32;
            kMaxShowPlayer: i32 = 5i32;
            kNoNamePlayerLocalizationKey: &'static str = "NO_NAME_PLAYER";
        }
        types {
            #[cfg(feature = "EnterPlayerGuestNameViewController+FinishDelegate")]
            pub FinishDelegate = crate::GlobalNamespace::EnterPlayerGuestNameViewController_FinishDelegate;
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn Init(didFinishCallback: __il::Gc<crate::GlobalNamespace::EnterPlayerGuestNameViewController_FinishDelegate>);
            ctor fn New();
            inst fn OkButtonPressed();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_EnterPlayerGuestNameViewController+FinishDelegate")]
cordl_type! {
    #[il2cpp("", "EnterPlayerGuestNameViewController/FinishDelegate", feature = "EnterPlayerGuestNameViewController+FinishDelegate")]
    class EnterPlayerGuestNameViewController_FinishDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(viewController: __il::Gc<crate::GlobalNamespace::EnterPlayerGuestNameViewController>, playerName: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(viewController: __il::Gc<crate::GlobalNamespace::EnterPlayerGuestNameViewController>, playerName: __il::Gc<__il::Il2CppString>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
