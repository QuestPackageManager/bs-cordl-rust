use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ResultObjectiveListItemsList")]
cordl_type! {
    #[il2cpp("", "ResultObjectiveListItemsList", feature = "ResultObjectiveListItemsList")]
    class ResultObjectiveListItemsList: crate::HMUI::UIItemsList_1<__il::Gc<crate::GlobalNamespace::ResultObjectiveListItem>>, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
