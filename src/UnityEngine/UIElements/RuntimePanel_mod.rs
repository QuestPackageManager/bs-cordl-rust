use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+RuntimePanel")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "RuntimePanel", feature = "UnityEngine+UIElements+RuntimePanel")]
    class RuntimePanel: crate::UnityEngine::UIElements::BaseRuntimePanel {
        implements {
            crate::System::IDisposable,
            crate::UnityEngine::UIElements::IPanel,
            crate::UnityEngine::UIElements::IRuntimePanel,
        }
        fields {
            pub m_PanelSettings: __il::Gc<crate::UnityEngine::UIElements::PanelSettings>,
        }
        methods {
            static fn Create(ownerObject: __il::Gc<crate::UnityEngine::ScriptableObject>) -> __il::Gc<crate::UnityEngine::UIElements::RuntimePanel>;
            ctor fn New(ownerObject: __il::Gc<crate::UnityEngine::ScriptableObject>);
            inst fn OnElementFocus(evt: __il::Gc<crate::UnityEngine::UIElements::FocusEvent>);
            virtual(60) fn Update();
            inst fn _ctor(ownerObject: __il::Gc<crate::UnityEngine::ScriptableObject>) = ".ctor";
            inst fn get_panelSettings() -> __il::Gc<crate::UnityEngine::UIElements::PanelSettings>;
        }
    }
}
