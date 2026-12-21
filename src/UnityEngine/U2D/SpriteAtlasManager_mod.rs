use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+U2D+SpriteAtlasManager")]
cordl_type! {
    #[il2cpp("UnityEngine.U2D", "SpriteAtlasManager", feature = "UnityEngine+U2D+SpriteAtlasManager")]
    class SpriteAtlasManager: __il::Il2CppObject {
        methods {
            static fn PostRegisteredAtlas(spriteAtlas: __il::Gc<crate::UnityEngine::U2D::SpriteAtlas>);
            static fn Register(spriteAtlas: __il::Gc<crate::UnityEngine::U2D::SpriteAtlas>);
            static fn Register_Injected(spriteAtlas: crate::System::IntPtr);
            static fn RequestAtlas(tag: __il::Gc<__il::Il2CppString>) -> bool;
            static fn add_atlasRegistered(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::U2D::SpriteAtlas>>>);
            static fn remove_atlasRegistered(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::U2D::SpriteAtlas>>>);
        }
    }
}
