use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+ConnectedPlayerName")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "ConnectedPlayerName", feature = "BeatSaber+AvatarCore+ConnectedPlayerName")]
    class ConnectedPlayerName: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _nameText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
