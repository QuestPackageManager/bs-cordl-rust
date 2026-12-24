use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+AtlasBase")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "AtlasBase", feature = "UnityEngine+UIElements+AtlasBase")]
    class AtlasBase: __il::Il2CppObject, contract = AtlasBase_Methods {
        fields {
            pub textureRegistry: __il::Gc<crate::UnityEngine::UIElements::TextureRegistry>,
        }
        methods {
            inst fn InvokeAssignedToPanel(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            inst fn InvokeRemovedFromPanel(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            inst fn InvokeUpdateDynamicTextures(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            ctor fn New();
            virtual(7) fn OnAssignedToPanel(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            virtual(8) fn OnRemovedFromPanel(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            virtual(9) fn OnUpdateDynamicTextures(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            static fn RepaintTexturedElements(panel: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
            virtual(6) fn Reset();
            virtual(5) fn ReturnAtlas(ctx: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, src: __il::Gc<crate::UnityEngine::Texture2D>, atlas: crate::UnityEngine::UIElements::TextureId);
            inst fn SetDynamicTexture(id: crate::UnityEngine::UIElements::TextureId, texture: __il::Gc<crate::UnityEngine::Texture>);
            virtual(4) fn TryGetAtlas(ctx: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, src: __il::Gc<crate::UnityEngine::Texture2D>, atlas: __il::ByRefMut<crate::UnityEngine::UIElements::TextureId>, atlasRect: __il::ByRefMut<crate::UnityEngine::RectInt>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
