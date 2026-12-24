use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+U2D+SpriteAtlas")]
cordl_type! {
    #[il2cpp("UnityEngine.U2D", "SpriteAtlas", feature = "UnityEngine+U2D+SpriteAtlas")]
    class SpriteAtlas: crate::UnityEngine::Object, marker = UnityObject {
        methods {
            inst fn CanBindTo(sprite: __il::Gc<crate::UnityEngine::Sprite>) -> bool;
            static fn CanBindTo_Injected(_unity_self: crate::System::IntPtr, sprite: crate::System::IntPtr) -> bool;
            inst fn GetSprite(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Sprite>;
            static fn GetSprite_Injected(_unity_self: crate::System::IntPtr, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> crate::System::IntPtr;
            inst fn GetSpritesScripting(sprites: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Sprite>>>) -> i32;
            static fn GetSpritesScripting_Injected(_unity_self: crate::System::IntPtr, sprites: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Sprite>>>) -> i32;
            inst fn GetSpritesWithNameScripting(sprites: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Sprite>>>, name: __il::Gc<__il::Il2CppString>) -> i32;
            static fn GetSpritesWithNameScripting_Injected(_unity_self: crate::System::IntPtr, sprites: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Sprite>>>, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> i32;
            inst fn GetSprites_Il2CppArray0(sprites: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Sprite>>>) -> i32 = "GetSprites";
            inst fn GetSprites_Il2CppString1(sprites: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Sprite>>>, name: __il::Gc<__il::Il2CppString>) -> i32 = "GetSprites";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_isVariant() -> bool;
            static fn get_isVariant_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_spriteCount() -> i32;
            static fn get_spriteCount_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_tag() -> __il::Gc<__il::Il2CppString>;
            static fn get_tag_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
        }
    }
}
