use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StandardLevelBuyInfoView")]
cordl_type! {
    #[il2cpp("", "StandardLevelBuyInfoView", feature = "StandardLevelBuyInfoView")]
    class StandardLevelBuyInfoView: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _text: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _buyLevelButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _openPackButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _buyPackButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _steamMessageGameObject: __il::Gc<crate::UnityEngine::GameObject>,
        }
        methods {
            ctor fn New();
            inst fn RefreshView(infoText: __il::Gc<__il::Il2CppString>, canBuyPack: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_buyLevelButton() -> __il::Gc<crate::UnityEngine::UI::Button>;
            inst fn get_buyPackButton() -> __il::Gc<crate::UnityEngine::UI::Button>;
            inst fn get_openPackButton() -> __il::Gc<crate::UnityEngine::UI::Button>;
        }
    }
}
