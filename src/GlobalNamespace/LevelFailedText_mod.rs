use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelFailedText")]
cordl_type! {
    #[il2cpp("", "LevelFailedText", feature = "LevelFailedText")]
    class LevelFailedText: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _text: __il::Gc<crate::TMPro::TMP_Text>,
            pub _localizedText: __il::Gc<crate::BGLib::Polyglot::LocalizedTextMeshPro>,
        }
        methods {
            ctor fn New();
            inst fn OverrideText(text: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
        }
    }
}
