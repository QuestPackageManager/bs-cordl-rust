use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EventSystems+UIBehaviour")]
cordl_type! {
    #[il2cpp("UnityEngine.EventSystems", "UIBehaviour", feature = "UnityEngine+EventSystems+UIBehaviour")]
    class UIBehaviour: crate::UnityEngine::MonoBehaviour, contract = UIBehaviour_Methods, marker = UnityObject {
        methods {
            virtual(4) fn Awake();
            virtual(9) fn IsActive() -> bool;
            inst fn IsDestroyed() -> bool;
            ctor fn New();
            virtual(11) fn OnBeforeTransformParentChanged();
            virtual(14) fn OnCanvasGroupChanged();
            virtual(15) fn OnCanvasHierarchyChanged();
            virtual(8) fn OnDestroy();
            virtual(13) fn OnDidApplyAnimationProperties();
            virtual(7) fn OnDisable();
            virtual(5) fn OnEnable();
            virtual(10) fn OnRectTransformDimensionsChange();
            virtual(12) fn OnTransformParentChanged();
            virtual(6) fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
