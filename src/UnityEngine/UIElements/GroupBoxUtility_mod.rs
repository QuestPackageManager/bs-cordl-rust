use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+GroupBoxUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "GroupBoxUtility", feature = "UnityEngine+UIElements+GroupBoxUtility")]
    class GroupBoxUtility: __il::Il2CppObject {
        methods {
            static fn FindOrCreateGroupManager(groupBox: __il::Gc<crate::UnityEngine::UIElements::IGroupBox>) -> __il::Gc<crate::UnityEngine::UIElements::IGroupManager>;
            static fn OnGroupBoxDetachedFromPanel(evt: __il::Gc<crate::UnityEngine::UIElements::DetachFromPanelEvent>);
            static fn OnOptionSelected<T>(selectedOption: T);
            static fn OnPanelDestroyed(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            static fn RegisterGroupBoxOption<T>(option: T);
            static fn UnregisterGroupBoxOption<T>(option: T);
        }
    }
}
