use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainMenuViewController")]
cordl_type! {
    #[il2cpp("", "MainMenuViewController", feature = "MainMenuViewController")]
    class MainMenuViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _soloButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _partyButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _campaignButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _quitButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _howToPlayButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _beatmapEditorButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _multiplayerButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _optionsButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _musicPackPromoButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _musicPackPromoBanner: __il::Gc<crate::GlobalNamespace::MusicPackPromoBanner>,
            pub _dlcPromoPanelModel: __il::Gc<crate::GlobalNamespace::DlcPromoPanelModel>,
            pub _analyticsModel: __il::Gc<crate::GlobalNamespace::IAnalyticsModel>,
            pub didFinishEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MainMenuViewController>, crate::GlobalNamespace::MainMenuViewController_MenuButton>>,
            pub promoButtonWasPressedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::DlcPromoPanelModel_PromoInfo>>>,
        }
        types {
            #[cfg(feature = "MainMenuViewController+MenuButton")]
            pub MenuButton = crate::GlobalNamespace::MainMenuViewController_MenuButton;
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleMainMenuPromoChanged();
            inst fn HandleMenuButton(menuButton: crate::GlobalNamespace::MainMenuViewController_MenuButton);
            ctor fn New();
            inst fn PackPromoButtonWasPressed();
            inst fn Update();
            inst fn _DidActivate_b__19_0() = "<DidActivate>b__19_0";
            inst fn _DidActivate_b__19_1() = "<DidActivate>b__19_1";
            inst fn _DidActivate_b__19_2() = "<DidActivate>b__19_2";
            inst fn _DidActivate_b__19_3() = "<DidActivate>b__19_3";
            inst fn _DidActivate_b__19_4() = "<DidActivate>b__19_4";
            inst fn _DidActivate_b__19_5() = "<DidActivate>b__19_5";
            inst fn _DidActivate_b__19_6() = "<DidActivate>b__19_6";
            inst fn _DidActivate_b__19_7() = "<DidActivate>b__19_7";
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MainMenuViewController>, crate::GlobalNamespace::MainMenuViewController_MenuButton>>);
            inst fn add_promoButtonWasPressedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::DlcPromoPanelModel_PromoInfo>>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MainMenuViewController>, crate::GlobalNamespace::MainMenuViewController_MenuButton>>);
            inst fn remove_promoButtonWasPressedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::DlcPromoPanelModel_PromoInfo>>>);
        }
    }
}
#[cfg(feature = "cordl_class_MainMenuViewController+MenuButton")]
cordl_type! {
    #[il2cpp("", "MainMenuViewController/MenuButton")]
    enum MainMenuViewController_MenuButton: i32 {
        BeatmapEditor = 2i32,
        FloorAdjust = 4i32,
        HowToPlay = 8i32,
        Multiplayer = 6i32,
        Options = 7i32,
        Party = 1i32,
        Quit = 5i32,
        SoloCampaign = 3i32,
        SoloFreePlay = 0i32,
    }
}
