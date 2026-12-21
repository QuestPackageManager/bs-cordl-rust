use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextHandlePermanentCache")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextHandlePermanentCache", feature = "UnityEngine+TextCore+Text+TextHandlePermanentCache")]
    class TextHandlePermanentCache: __il::Il2CppObject {
        fields {
            pub s_TextInfoPool: __il::Gc<crate::System::Collections::Generic::LinkedList_1<__il::Gc<crate::UnityEngine::TextCore::Text::TextInfo>>>,
            pub syncRoot: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            virtual(4) fn AddTextInfoToCache(textHandle: __il::Gc<crate::UnityEngine::TextCore::Text::TextHandle>);
            ctor fn New();
            inst fn RemoveTextInfoFromCache(textHandle: __il::Gc<crate::UnityEngine::TextCore::Text::TextHandle>);
            inst fn _ctor() = ".ctor";
        }
    }
}
