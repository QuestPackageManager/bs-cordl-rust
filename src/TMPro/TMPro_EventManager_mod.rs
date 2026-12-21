use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMPro_EventManager")]
cordl_type! {
    #[il2cpp("TMPro", "TMPro_EventManager", feature = "TMPro+TMPro_EventManager")]
    class TMPro_EventManager: __il::Il2CppObject {
        methods {
            static fn ON_COLOR_GRADIENT_PROPERTY_CHANGED(obj: __il::Gc<crate::UnityEngine::Object>);
            static fn ON_COMPUTE_DT_EVENT(Sender: __il::Gc<__il::Il2CppObject>, e: __il::Gc<crate::TMPro::Compute_DT_EventArgs>);
            static fn ON_DRAG_AND_DROP_MATERIAL_CHANGED(sender: __il::Gc<crate::UnityEngine::GameObject>, currentMaterial: __il::Gc<crate::UnityEngine::Material>, newMaterial: __il::Gc<crate::UnityEngine::Material>);
            static fn ON_FONT_PROPERTY_CHANGED(isChanged: bool, obj: __il::Gc<crate::UnityEngine::Object>);
            static fn ON_MATERIAL_PROPERTY_CHANGED(isChanged: bool, mat: __il::Gc<crate::UnityEngine::Material>);
            static fn ON_RESOURCES_LOADED();
            static fn ON_SPRITE_ASSET_PROPERTY_CHANGED(isChanged: bool, obj: __il::Gc<crate::UnityEngine::Object>);
            static fn ON_TEXTMESHPRO_PROPERTY_CHANGED(isChanged: bool, obj: __il::Gc<crate::UnityEngine::Object>);
            static fn ON_TEXTMESHPRO_UGUI_PROPERTY_CHANGED(isChanged: bool, obj: __il::Gc<crate::UnityEngine::Object>);
            static fn ON_TEXT_CHANGED(obj: __il::Gc<crate::UnityEngine::Object>);
            static fn ON_TEXT_STYLE_PROPERTY_CHANGED(isChanged: bool);
            static fn ON_TMP_SETTINGS_CHANGED();
        }
    }
}
