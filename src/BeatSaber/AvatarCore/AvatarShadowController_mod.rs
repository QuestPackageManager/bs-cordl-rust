use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+AvatarShadowController")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "AvatarShadowController", feature = "BeatSaber+AvatarCore+AvatarShadowController")]
    class AvatarShadowController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _spriteRenderer: __il::Gc<crate::UnityEngine::SpriteRenderer>,
            pub _distanceScale: f32,
            pub _scale: f32,
            pub _alpha: f32,
            pub _floorYPos: f32,
            pub _floorYPosLocal: bool,
            pub _avatarController: __il::Gc<crate::BeatSaber::AvatarCore::AvatarController>,
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
        }
        methods {
            inst fn FollowPosition(followPosition: crate::UnityEngine::Vector3);
            ctor fn New();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
