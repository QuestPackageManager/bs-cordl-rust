use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TrailerGameplayManager")]
cordl_type! {
    #[il2cpp("", "TrailerGameplayManager", feature = "TrailerGameplayManager")]
    class TrailerGameplayManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _disableMainCamera: bool,
            pub _gameScenesManager: __il::Gc<crate::GlobalNamespace::GameScenesManager>,
            pub _gameSongController: __il::Gc<crate::GlobalNamespace::GameSongController>,
            pub _mainCamera: __il::Gc<crate::GlobalNamespace::MainCamera>,
        }
        methods {
            ctor fn New();
            inst fn Start() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
        }
    }
}
