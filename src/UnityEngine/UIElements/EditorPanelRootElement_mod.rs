use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EditorPanelRootElement")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EditorPanelRootElement", feature = "UnityEngine+UIElements+EditorPanelRootElement")]
    class EditorPanelRootElement: crate::UnityEngine::UIElements::PanelRootElement {
        methods {
            ctor fn New();
            inst fn OnEventCompletedAtAnyTarget(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            inst fn _ctor() = ".ctor";
        }
    }
}
