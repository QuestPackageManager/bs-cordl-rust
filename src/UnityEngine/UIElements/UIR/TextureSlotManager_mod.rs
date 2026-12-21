use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+TextureSlotManager")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "TextureSlotManager", feature = "UnityEngine+UIElements+UIR+TextureSlotManager")]
    class TextureSlotManager: __il::Il2CppObject {
        fields {
            pub m_Textures: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::TextureId>>,
            pub m_LastUseTime: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_CurrentTime: i32,
            pub m_BatchTime: i32,
            pub m_GpuTextures: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub m_SlotCount: i32,
            pub _FreeSlots_k__BackingField: i32,
            pub textureRegistry: __il::Gc<crate::UnityEngine::UIElements::TextureRegistry>,
        }
        methods {
            inst fn Bind(id: crate::UnityEngine::UIElements::TextureId, sdfScale: f32, sharpness: f32, isPremultiplied: bool, slot: i32, mat: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, commandList: __il::Gc<crate::UnityEngine::UIElements::UIR::CommandList>);
            inst fn FindOldestSlot() -> i32;
            inst fn IndexOf(id: crate::UnityEngine::UIElements::TextureId) -> i32;
            inst fn MarkUsed(slotIndex: i32);
            ctor fn New();
            inst fn Reset();
            inst fn SetGpuData(slotIndex: i32, id: crate::UnityEngine::UIElements::TextureId, textureWidth: i32, textureHeight: i32, sdfScale: f32, sharpness: f32, isPremultiplied: bool);
            inst fn StartNewBatch(slotCount: i32);
            inst fn Unbind(first: i32, count: i32);
            inst fn _ctor() = ".ctor";
            inst fn get_FreeSlots() -> i32;
            inst fn set_FreeSlots(value: i32);
        }
    }
}
