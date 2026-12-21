use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameplayModifierInfoListItemsList")]
cordl_type! {
    #[il2cpp("", "GameplayModifierInfoListItemsList", feature = "GameplayModifierInfoListItemsList")]
    class GameplayModifierInfoListItemsList: crate::HMUI::UIItemsList_1<__il::Gc<crate::GlobalNamespace::GameplayModifierInfoListItem>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
