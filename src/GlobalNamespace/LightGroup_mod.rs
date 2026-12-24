use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightGroup")]
cordl_type! {
    #[il2cpp("", "LightGroup", feature = "LightGroup")]
    class LightGroup: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _lightGroupSO: __il::Gc<crate::GlobalNamespace::LightGroupSO>,
            pub _lightWithIdManager: __il::Gc<crate::GlobalNamespace::LightWithIdManager>,
            pub respawnEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::GameObject>>>,
            pub didRefreshContentEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::GameObject>>>,
        }
        methods {
            ctor fn New();
            inst fn SetColor(color: crate::UnityEngine::Color);
            inst fn _ctor() = ".ctor";
            inst fn add_didRefreshContentEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::GameObject>>>);
            inst fn add_respawnEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::GameObject>>>);
            inst fn get_countProvider() -> __il::Gc<crate::GlobalNamespace::LightGroupCountProvider>;
            inst fn get_groupId() -> i32;
            inst fn get_ignoreLightGroupEffectManager() -> bool;
            inst fn get_lightGroupSO() -> __il::Gc<crate::GlobalNamespace::LightGroupSO>;
            inst fn get_numberOfElements() -> i32;
            inst fn get_sameIdElements() -> i32;
            inst fn get_startLightId() -> i32;
            inst fn remove_didRefreshContentEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::GameObject>>>);
            inst fn remove_respawnEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::GameObject>>>);
        }
    }
}
