use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SyncText")]
cordl_type! {
    #[il2cpp("", "SyncText", feature = "SyncText")]
    class SyncText: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _otherTextComponent: __il::Gc<crate::TMPro::TMP_Text>,
            pub _textComponent: __il::Gc<crate::TMPro::TMP_Text>,
        }
        methods {
            inst fn HandleTextChanged(obj: __il::Gc<crate::UnityEngine::Object>);
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn UpdateText();
            inst fn _ctor() = ".ctor";
        }
    }
}
