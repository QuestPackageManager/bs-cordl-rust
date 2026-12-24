use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AnniversaryManager")]
cordl_type! {
    #[il2cpp("", "AnniversaryManager", feature = "AnniversaryManager")]
    class AnniversaryManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _fireworksController: __il::Gc<crate::GlobalNamespace::FireworksController>,
            pub _mainMenuViewController: __il::Gc<crate::GlobalNamespace::MainMenuViewController>,
        }
        methods {
            inst fn HandleMainMenuViewControllerDidFinish(mainMenuViewController: __il::Gc<crate::GlobalNamespace::MainMenuViewController>, menuButton: crate::GlobalNamespace::MainMenuViewController_MenuButton);
            inst fn HandleMainMenuViewControllerPromoButtonWasPressed(promoInfo: __il::Gc<crate::GlobalNamespace::DlcPromoPanelModel_PromoInfo>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn StartFireworks();
            inst fn StopFireworks();
            inst fn _ctor() = ".ctor";
        }
    }
}
