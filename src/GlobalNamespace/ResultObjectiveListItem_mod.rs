use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ResultObjectiveListItem")]
cordl_type! {
    #[il2cpp("", "ResultObjectiveListItem", feature = "ResultObjectiveListItem")]
    class ResultObjectiveListItem: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _icon: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _iconGlow: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _titleText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _conditionText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _valueText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_conditionText(value: __il::Gc<__il::Il2CppString>);
            inst fn set_hideConditionText(value: bool);
            inst fn set_hideValueText(value: bool);
            inst fn set_icon(value: __il::Gc<crate::UnityEngine::Sprite>);
            inst fn set_iconColor(value: crate::UnityEngine::Color);
            inst fn set_iconGlow(value: __il::Gc<crate::UnityEngine::Sprite>);
            inst fn set_title(value: __il::Gc<__il::Il2CppString>);
            inst fn set_valueText(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
