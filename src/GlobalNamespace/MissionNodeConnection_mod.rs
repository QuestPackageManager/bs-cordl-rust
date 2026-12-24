use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionNodeConnection")]
cordl_type! {
    #[il2cpp("", "MissionNodeConnection", feature = "MissionNodeConnection")]
    class MissionNodeConnection: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _separator: f32,
            pub _width: f32,
            pub _rectTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _image: __il::Gc<crate::UnityEngine::UI::Image>,
            pub _parentMissionNode: __il::Gc<crate::GlobalNamespace::MissionNodeVisualController>,
            pub _childMissionNode: __il::Gc<crate::GlobalNamespace::MissionNodeVisualController>,
            pub _animator: __il::Gc<crate::UnityEngine::Animator>,
            pub _parentMissionNodePosition: crate::UnityEngine::Vector2,
            pub _childMissionNodePosition: crate::UnityEngine::Vector2,
            pub _isActive: bool,
        }
        methods {
            inst fn MissionConnectionEnabledDidFinish();
            ctor fn New();
            inst fn SetActive(animated: bool);
            inst fn Setup(parentMissionNode: __il::Gc<crate::GlobalNamespace::MissionNodeVisualController>, childMissionNode: __il::Gc<crate::GlobalNamespace::MissionNodeVisualController>);
            inst fn UpdateConnectionRectTransform();
            inst fn _ctor() = ".ctor";
            inst fn get_childMissionNode() -> __il::Gc<crate::GlobalNamespace::MissionNodeVisualController>;
            inst fn get_isActive() -> bool;
            inst fn get_parentMissionNode() -> __il::Gc<crate::GlobalNamespace::MissionNodeVisualController>;
        }
    }
}
