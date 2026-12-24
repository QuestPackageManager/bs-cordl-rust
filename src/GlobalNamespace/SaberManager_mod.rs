use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SaberManager")]
cordl_type! {
    #[il2cpp("", "SaberManager", feature = "SaberManager")]
    class SaberManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _leftSaber: __il::Gc<crate::GlobalNamespace::Saber>,
            pub _rightSaber: __il::Gc<crate::GlobalNamespace::Saber>,
            pub _initData: __il::Gc<crate::GlobalNamespace::SaberManager_InitData>,
            pub _started: bool,
            pub didUpdateSaberPositionsEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::Saber>, __il::Gc<crate::GlobalNamespace::Saber>>>,
        }
        types {
            #[cfg(feature = "SaberManager+InitData")]
            pub InitData = crate::GlobalNamespace::SaberManager_InitData;
        }
        methods {
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn RefreshSabers();
            inst fn SaberForType(saberType: crate::GlobalNamespace::SaberType) -> __il::Gc<crate::GlobalNamespace::Saber>;
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn add_didUpdateSaberPositionsEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::Saber>, __il::Gc<crate::GlobalNamespace::Saber>>>);
            inst fn get_leftSaber() -> __il::Gc<crate::GlobalNamespace::Saber>;
            inst fn get_rightSaber() -> __il::Gc<crate::GlobalNamespace::Saber>;
            inst fn remove_didUpdateSaberPositionsEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::Saber>, __il::Gc<crate::GlobalNamespace::Saber>>>);
            inst fn set_disableSabers(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_SaberManager+InitData")]
cordl_type! {
    #[il2cpp("", "SaberManager/InitData", feature = "SaberManager+InitData")]
    class SaberManager_InitData: __il::Il2CppObject {
        fields {
            pub oneSaberMode: bool,
            pub oneSaberType: crate::GlobalNamespace::SaberType,
        }
        methods {
            ctor fn New(oneSaberMode: bool, oneSaberType: crate::GlobalNamespace::SaberType);
            inst fn _ctor(oneSaberMode: bool, oneSaberType: crate::GlobalNamespace::SaberType) = ".ctor";
        }
    }
}
