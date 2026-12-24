use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MoveBackWall")]
cordl_type! {
    #[il2cpp("", "MoveBackWall", feature = "MoveBackWall")]
    class MoveBackWall: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _fadeInRegion: f32,
            pub _meshRenderer: __il::Gc<crate::UnityEngine::MeshRenderer>,
            pub _playerTransforms: __il::Gc<crate::GlobalNamespace::PlayerTransforms>,
            pub _thisZ: f32,
            pub _isVisible: bool,
            pub _material: __il::Gc<crate::UnityEngine::Material>,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
