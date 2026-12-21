use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextCacheEntryNodeExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextCacheEntryNodeExtensions", feature = "UnityEngine+TextCore+Text+TextCacheEntryNodeExtensions")]
    class TextCacheEntryNodeExtensions: __il::Il2CppObject {
        methods {
            static fn SetTextHandle(node: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<crate::UnityEngine::TextCore::Text::TextCacheEntry>>, newTextHandle: __il::Gc<crate::UnityEngine::TextCore::Text::TextHandle>);
            static fn SetTime(node: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<crate::UnityEngine::TextCore::Text::TextCacheEntry>>, newTime: f32);
        }
    }
}
