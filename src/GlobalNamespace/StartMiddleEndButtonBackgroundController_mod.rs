use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StartMiddleEndButtonBackgroundController")]
cordl_type! {
    #[il2cpp("", "StartMiddleEndButtonBackgroundController", feature = "StartMiddleEndButtonBackgroundController")]
    class StartMiddleEndButtonBackgroundController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _startSprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub _middleSprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub _endSprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub _image: __il::Gc<crate::HMUI::ImageView>,
        }
        methods {
            ctor fn New();
            inst fn SetEndSprite();
            inst fn SetMiddleSprite();
            inst fn SetStartSprite();
            inst fn _ctor() = ".ctor";
        }
    }
}
