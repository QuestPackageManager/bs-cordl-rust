use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextEventManager")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextEventManager", feature = "UnityEngine+TextCore+Text+TextEventManager")]
    class TextEventManager: __il::Il2CppObject {
        methods {
            static fn ON_FONT_PROPERTY_CHANGED(isChanged: bool, font: __il::Gc<crate::UnityEngine::Object>);
        }
    }
}
