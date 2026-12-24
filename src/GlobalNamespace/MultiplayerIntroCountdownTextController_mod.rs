use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerIntroCountdownTextController")]
cordl_type! {
    #[il2cpp("", "MultiplayerIntroCountdownTextController", feature = "MultiplayerIntroCountdownTextController")]
    class MultiplayerIntroCountdownTextController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _texts: __il::Gc<__il::Il2CppArray<__il::Gc<crate::TMPro::TextMeshPro>>>,
        }
        methods {
            ctor fn New();
            inst fn SetDistances(distance: f32);
            inst fn SetText(text: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
            inst fn get_alpha() -> f32;
            inst fn get_fontSize() -> f32;
            inst fn set_alpha(value: f32);
            inst fn set_fontSize(value: f32);
            inst fn set_hide(value: bool);
        }
    }
}
