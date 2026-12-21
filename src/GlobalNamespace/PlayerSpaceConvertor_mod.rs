use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerSpaceConvertor")]
cordl_type! {
    #[il2cpp("", "PlayerSpaceConvertor", feature = "PlayerSpaceConvertor")]
    class PlayerSpaceConvertor: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _worldToPlayerSpaceRotation: crate::UnityEngine::Quaternion,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_worldToPlayerSpaceRotation() -> crate::UnityEngine::Quaternion;
        }
    }
}
