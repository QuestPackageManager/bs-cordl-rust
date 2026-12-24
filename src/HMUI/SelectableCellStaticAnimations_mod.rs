use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+SelectableCellStaticAnimations")]
cordl_type! {
    #[il2cpp("HMUI", "SelectableCellStaticAnimations", feature = "HMUI+SelectableCellStaticAnimations")]
    class SelectableCellStaticAnimations: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _selectableCell: __il::Gc<crate::HMUI::SelectableCell>,
            pub _normalAnimationClip: __il::Gc<crate::UnityEngine::AnimationClip>,
            pub _highlightedAnimationClip: __il::Gc<crate::UnityEngine::AnimationClip>,
            pub _selectedAnimationClip: __il::Gc<crate::UnityEngine::AnimationClip>,
            pub _selectedAndHighlightedAnimationClip: __il::Gc<crate::UnityEngine::AnimationClip>,
        }
        methods {
            inst fn Awake();
            inst fn HandleHighlightDidChange(selectableCell: __il::Gc<crate::HMUI::SelectableCell>, transitionType: crate::HMUI::SelectableCell_TransitionType);
            inst fn HandleSelectionDidChange(selectableCell: __il::Gc<crate::HMUI::SelectableCell>, transitionType: crate::HMUI::SelectableCell_TransitionType, changeOwner: __il::Gc<__il::Il2CppObject>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn RefreshVisuals();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
