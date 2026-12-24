use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+AvatarVisualController")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "AvatarVisualController", feature = "BeatSaber+AvatarCore+AvatarVisualController")]
    class AvatarVisualController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _avatarController: __il::Gc<crate::BeatSaber::AvatarCore::AvatarController>,
        }
        methods {
            ctor fn New();
            inst fn SetLightColor(color: crate::UnityEngine::Color);
            inst fn WaitForAvatarLoadAndSetLightColor(color: crate::UnityEngine::Color) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn __SetAvatarController(avatarController: __il::Gc<crate::BeatSaber::AvatarCore::AvatarController>);
            inst fn _ctor() = ".ctor";
        }
    }
}
