use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+UI+MultiplayerEventSystem")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.UI", "MultiplayerEventSystem", feature = "UnityEngine+InputSystem+UI+MultiplayerEventSystem")]
    class MultiplayerEventSystem: crate::UnityEngine::EventSystems::EventSystem, marker = UnityObject {
        fields {
            pub m_PlayerRoot: __il::Gc<crate::UnityEngine::GameObject>,
        }
        methods {
            inst fn InitializePlayerRoot();
            ctor fn New();
            virtual(7) fn OnDisable();
            virtual(5) fn OnEnable();
            virtual(18) fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_playerRoot() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn set_playerRoot(value: __il::Gc<crate::UnityEngine::GameObject>);
        }
    }
}
