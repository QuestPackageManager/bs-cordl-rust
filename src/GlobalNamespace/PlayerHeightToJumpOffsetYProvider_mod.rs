use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerHeightToJumpOffsetYProvider")]
cordl_type! {
    #[il2cpp("", "PlayerHeightToJumpOffsetYProvider", feature = "PlayerHeightToJumpOffsetYProvider")]
    class PlayerHeightToJumpOffsetYProvider: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IJumpOffsetYProvider,
            crate::System::IDisposable,
            crate::Zenject::IInitializable,
        }
        fields {
            pub _playerHeightDetector: __il::Gc<crate::GlobalNamespace::PlayerHeightDetector>,
            pub _jumpOffsetY: f32,
        }
        methods {
            inst fn Dispose();
            inst fn HandlePlayerHeightDidChange(playerHeight: f32);
            inst fn Initialize();
            static fn JumpOffsetYForPlayerHeight(playerHeight: f32) -> f32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_jumpOffsetY() -> f32;
        }
    }
}
