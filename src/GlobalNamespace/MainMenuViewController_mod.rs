use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainMenuViewController")]
cordl_type! {
    #[il2cpp("", "MainMenuViewController", feature = "MainMenuViewController")]
    class MainMenuViewController: crate::HMUI::ViewController {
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
            pub _isLoadingPackPromoData: bool,
        }
        types {
            #[cfg(feature = "MainMenuViewController+MenuButton")]
            pub MenuButton = crate::GlobalNamespace::MainMenuViewController_MenuButton;
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            inst fn HandleMenuButton(menuButton: crate::GlobalNamespace::MainMenuViewController_MenuButton);
            inst fn LoadMusicPackPromoDataAsync();
            ctor fn New();
            inst fn PackPromoButtonWasPressed();
            inst fn _DidActivate_b__20_0() = "<DidActivate>b__20_0";
            inst fn _DidActivate_b__20_1() = "<DidActivate>b__20_1";
            inst fn _DidActivate_b__20_2() = "<DidActivate>b__20_2";
            inst fn _DidActivate_b__20_3() = "<DidActivate>b__20_3";
            inst fn _DidActivate_b__20_4() = "<DidActivate>b__20_4";
            inst fn _DidActivate_b__20_5() = "<DidActivate>b__20_5";
            inst fn _DidActivate_b__20_6() = "<DidActivate>b__20_6";
            inst fn _DidActivate_b__20_7() = "<DidActivate>b__20_7";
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
