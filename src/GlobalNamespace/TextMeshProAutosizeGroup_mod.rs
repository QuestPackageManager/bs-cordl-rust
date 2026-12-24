use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TextMeshProAutosizeGroup")]
cordl_type! {
    #[il2cpp("", "TextMeshProAutosizeGroup", feature = "TextMeshProAutosizeGroup")]
    class TextMeshProAutosizeGroup: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _texts: __il::Gc<__il::Il2CppArray<__il::Gc<crate::TMPro::TMP_Text>>>,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
