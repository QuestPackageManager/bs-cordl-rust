use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GuestNameButtonsListItemsList")]
cordl_type! {
    #[il2cpp("", "GuestNameButtonsListItemsList", feature = "GuestNameButtonsListItemsList")]
    class GuestNameButtonsListItemsList: crate::HMUI::UIItemsList_1<__il::Gc<crate::GlobalNamespace::GuestNameButtonsListItem>>, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
