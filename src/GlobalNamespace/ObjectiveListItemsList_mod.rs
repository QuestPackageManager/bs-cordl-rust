use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ObjectiveListItemsList")]
cordl_type! {
    #[il2cpp("", "ObjectiveListItemsList", feature = "ObjectiveListItemsList")]
    class ObjectiveListItemsList: crate::HMUI::UIItemsList_1<__il::Gc<crate::GlobalNamespace::ObjectiveListItem>>, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
