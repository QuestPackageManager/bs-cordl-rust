use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FillIndicator")]
cordl_type! {
    #[il2cpp("", "FillIndicator", feature = "FillIndicator")]
    class FillIndicator: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _bgImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _image: __il::Gc<crate::UnityEngine::UI::Image>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_fillAmount() -> f32;
            inst fn set_fillAmount(value: f32);
        }
    }
}
