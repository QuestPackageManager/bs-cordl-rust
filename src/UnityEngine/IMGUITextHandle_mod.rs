use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+IMGUITextHandle")]
cordl_type! {
    #[il2cpp("UnityEngine", "IMGUITextHandle", feature = "UnityEngine+IMGUITextHandle")]
    class IMGUITextHandle: crate::UnityEngine::TextCore::Text::TextHandle {
        fields {
            pub tuple: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::UnityEngine::IMGUITextHandle_TextHandleTuple>>>,
            pub isCachedOnNative: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+IMGUITextHandle+TextHandleTuple")]
            pub TextHandleTuple = crate::UnityEngine::IMGUITextHandle_TextHandleTuple;
        }
        methods {
            static fn ClearUnusedTextHandles();
            static fn ConvertGUIStyleToGenerationSettings(settings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>, style: __il::Gc<crate::UnityEngine::GUIStyle>, textColor: crate::UnityEngine::Color, text: __il::Gc<__il::Il2CppString>, rect: crate::UnityEngine::Rect);
            static fn EmptyManagedCache();
            static fn GetLineHeight(style: __il::Gc<crate::UnityEngine::GUIStyle>) -> f32;
            virtual(4) fn GetPixelsPerPoint() -> f32;
            static fn GetTextHandle_GUIStyle_Rect_Il2CppString_Color32_0(style: __il::Gc<crate::UnityEngine::GUIStyle>, position: crate::UnityEngine::Rect, content: __il::Gc<__il::Il2CppString>, textColor: crate::UnityEngine::Color32) -> __il::Gc<crate::UnityEngine::IMGUITextHandle> = "GetTextHandle";
            static fn GetTextHandle_GUIStyle_Rect_Il2CppString_Color32_ByRefMut1(style: __il::Gc<crate::UnityEngine::GUIStyle>, position: crate::UnityEngine::Rect, content: __il::Gc<__il::Il2CppString>, textColor: crate::UnityEngine::Color32, isCached: __il::ByRefMut<bool>) -> __il::Gc<crate::UnityEngine::IMGUITextHandle> = "GetTextHandle";
            static fn GetTextHandle_TextGenerationSettings__cordl_bool_ByRefMut2(settings: __il::Gc<crate::UnityEngine::TextCore::Text::TextGenerationSettings>, isCalledFromNative: bool, isCached: __il::ByRefMut<bool>) -> __il::Gc<crate::UnityEngine::IMGUITextHandle> = "GetTextHandle";
            virtual(10) fn IsAdvancedTextEnabledForElement() -> bool;
            static fn LegacyClippingToNewOverflow(clipping: crate::UnityEngine::TextClipping) -> crate::UnityEngine::TextCore::Text::TextOverflowMode;
            ctor fn New();
            static fn ShouldCleanup(currentTime: f32, lastTime: f32, cleanupThreshold: f32) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+IMGUITextHandle+TextHandleTuple")]
cordl_type! {
    #[il2cpp("UnityEngine", "IMGUITextHandle/TextHandleTuple", feature = "UnityEngine+IMGUITextHandle+TextHandleTuple")]
    class IMGUITextHandle_TextHandleTuple: __il::Il2CppObject {
        fields {
            pub lastTimeUsed: f32,
            pub hashCode: i32,
        }
        methods {
            ctor fn New(lastTimeUsed: f32, hashCode: i32);
            inst fn _ctor(lastTimeUsed: f32, hashCode: i32) = ".ctor";
        }
    }
}
