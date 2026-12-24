use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ResizableTextMeshPro")]
cordl_type! {
    #[il2cpp("", "ResizableTextMeshPro", feature = "ResizableTextMeshPro")]
    class ResizableTextMeshPro: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _textMeshPro: __il::Gc<crate::TMPro::TMP_Text>,
            pub _rectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _textExtraSpace: f32,
        }
        methods {
            inst fn HandleTextDidChange(textMeshPro: __il::Gc<crate::UnityEngine::Object>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
