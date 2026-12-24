use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PanelChangedEventBase_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PanelChangedEventBase`1", feature = "UnityEngine+UIElements+PanelChangedEventBase_1")]
    class PanelChangedEventBase_1<T>: crate::UnityEngine::UIElements::EventBase_1<T>, contract = PanelChangedEventBase_1_Methods {
        fields {
            pub _originPanel_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::IPanel>,
            pub _destinationPanel_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::IPanel>,
        }
        methods {
            static fn GetPooled(originPanel: __il::Gc<crate::UnityEngine::UIElements::IPanel>, destinationPanel: __il::Gc<crate::UnityEngine::UIElements::IPanel>) -> T;
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_destinationPanel() -> __il::Gc<crate::UnityEngine::UIElements::IPanel>;
            inst fn get_originPanel() -> __il::Gc<crate::UnityEngine::UIElements::IPanel>;
            inst fn set_destinationPanel(value: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            inst fn set_originPanel(value: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
        }
    }
}
