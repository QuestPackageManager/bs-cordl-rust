use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ObjectiveListItem")]
cordl_type! {
    #[il2cpp("", "ObjectiveListItem", feature = "ObjectiveListItem")]
    class ObjectiveListItem: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _titleText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _conditionText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_conditionText(value: __il::Gc<__il::Il2CppString>);
            inst fn set_hideCondition(value: bool);
            inst fn set_title(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
