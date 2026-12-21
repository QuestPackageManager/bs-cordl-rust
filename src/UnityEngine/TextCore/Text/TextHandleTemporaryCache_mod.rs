use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextHandleTemporaryCache")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextHandleTemporaryCache", feature = "UnityEngine+TextCore+Text+TextHandleTemporaryCache")]
    class TextHandleTemporaryCache: __il::Il2CppObject {
        fields {
            pub s_Cache: __il::Gc<crate::System::Collections::Generic::LinkedList_1<crate::UnityEngine::TextCore::Text::TextCacheEntry>>,
            pub currentFrame: i32,
            pub syncRoot: __il::Gc<__il::Il2CppObject>,
        }
        consts {
            s_MinFramesInCache: i32 = 2i32;
        }
        methods {
            inst fn AddTextInfoToCache(textHandle: __il::Gc<crate::UnityEngine::TextCore::Text::TextHandle>, hashCode: i32);
            inst fn ClearTemporaryCache();
            ctor fn New();
            inst fn RecycleTextInfoFromCache(textHandle: __il::Gc<crate::UnityEngine::TextCore::Text::TextHandle>);
            inst fn RefreshCaching(textHandle: __il::Gc<crate::UnityEngine::TextCore::Text::TextHandle>);
            inst fn RemoveFromCache(handle: __il::Gc<crate::UnityEngine::TextCore::Text::TextHandle>);
            inst fn ResetEntryState(handle: __il::Gc<crate::UnityEngine::TextCore::Text::TextHandle>);
            inst fn UpdateCurrentFrame();
            inst fn _ctor() = ".ctor";
        }
    }
}
