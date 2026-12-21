use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+SpriteCharacter")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "SpriteCharacter", feature = "UnityEngine+TextCore+Text+SpriteCharacter")]
    class SpriteCharacter: crate::UnityEngine::TextCore::Text::TextElement {
        fields {
            pub m_Name: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
