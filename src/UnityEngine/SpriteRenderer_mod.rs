use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SpriteRenderer")]
cordl_type! {
    #[il2cpp("UnityEngine", "SpriteRenderer", feature = "UnityEngine+SpriteRenderer")]
    class SpriteRenderer: crate::UnityEngine::Renderer, marker = UnityObject {
        fields {
            pub m_SpriteChangeEvent: __il::Gc<crate::UnityEngine::Events::UnityEvent_1<__il::Gc<crate::UnityEngine::SpriteRenderer>>>,
        }
        methods {
            inst fn GetCurrentMeshData() -> crate::UnityEngine::Mesh_MeshDataArray;
            inst fn GetCurrentMeshDataPtr() -> crate::System::IntPtr;
            static fn GetCurrentMeshDataPtr_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn GetSecondaryTextureProperties(mbp: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>);
            static fn GetSecondaryTextureProperties_Injected(_unity_self: crate::System::IntPtr, mbp: crate::System::IntPtr);
            inst fn GetSpriteBounds() -> crate::UnityEngine::Bounds;
            inst fn Internal_GetSpriteBounds(mode: crate::UnityEngine::SpriteDrawMode) -> crate::UnityEngine::Bounds;
            static fn Internal_GetSpriteBounds_Injected(_unity_self: crate::System::IntPtr, mode: crate::UnityEngine::SpriteDrawMode, ret: __il::ByRefMut<crate::UnityEngine::Bounds>);
            inst fn InvokeSpriteChanged();
            ctor fn New();
            inst fn RegisterSpriteChangeCallback(callback: __il::Gc<crate::UnityEngine::Events::UnityAction_1<__il::Gc<crate::UnityEngine::SpriteRenderer>>>);
            inst fn UnregisterSpriteChangeCallback(callback: __il::Gc<crate::UnityEngine::Events::UnityAction_1<__il::Gc<crate::UnityEngine::SpriteRenderer>>>);
            inst fn _ctor() = ".ctor";
            inst fn get_adaptiveModeThreshold() -> f32;
            static fn get_adaptiveModeThreshold_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_color() -> crate::UnityEngine::Color;
            static fn get_color_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Color>);
            inst fn get_drawMode() -> crate::UnityEngine::SpriteDrawMode;
            static fn get_drawMode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::SpriteDrawMode;
            inst fn get_flipX() -> bool;
            static fn get_flipX_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_flipY() -> bool;
            static fn get_flipY_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_hasSpriteChangeEvents() -> bool;
            static fn get_hasSpriteChangeEvents_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_maskInteraction() -> crate::UnityEngine::SpriteMaskInteraction;
            static fn get_maskInteraction_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::SpriteMaskInteraction;
            inst fn get_shouldSupportTiling() -> bool;
            static fn get_shouldSupportTiling_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_size() -> crate::UnityEngine::Vector2;
            static fn get_size_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            inst fn get_sprite() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn get_spriteSortPoint() -> crate::UnityEngine::SpriteSortPoint;
            static fn get_spriteSortPoint_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::SpriteSortPoint;
            static fn get_sprite_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_tileMode() -> crate::UnityEngine::SpriteTileMode;
            static fn get_tileMode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::SpriteTileMode;
            inst fn set_adaptiveModeThreshold(value: f32);
            static fn set_adaptiveModeThreshold_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_color(value: crate::UnityEngine::Color);
            static fn set_color_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Color>);
            inst fn set_drawMode(value: crate::UnityEngine::SpriteDrawMode);
            static fn set_drawMode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::SpriteDrawMode);
            inst fn set_flipX(value: bool);
            static fn set_flipX_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_flipY(value: bool);
            static fn set_flipY_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_hasSpriteChangeEvents(value: bool);
            static fn set_hasSpriteChangeEvents_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_maskInteraction(value: crate::UnityEngine::SpriteMaskInteraction);
            static fn set_maskInteraction_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::SpriteMaskInteraction);
            inst fn set_size(value: crate::UnityEngine::Vector2);
            static fn set_size_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector2>);
            inst fn set_sprite(value: __il::Gc<crate::UnityEngine::Sprite>);
            inst fn set_spriteSortPoint(value: crate::UnityEngine::SpriteSortPoint);
            static fn set_spriteSortPoint_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::SpriteSortPoint);
            static fn set_sprite_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
            inst fn set_tileMode(value: crate::UnityEngine::SpriteTileMode);
            static fn set_tileMode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::SpriteTileMode);
        }
    }
}
