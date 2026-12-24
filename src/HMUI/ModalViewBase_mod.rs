use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ModalViewBase")]
cordl_type! {
    #[il2cpp("HMUI", "ModalViewBase", feature = "HMUI+ModalViewBase")]
    class ModalViewBase: crate::UnityEngine::MonoBehaviour, contract = ModalViewBase_Methods, marker = UnityObject {
        methods {
            abstract(7) fn Hide(animated: bool, finishedCallback: __il::Gc<crate::System::Action>);
            ctor fn New();
            abstract(6) fn Show(animated: bool, moveToCenter: bool, finishedCallback: __il::Gc<crate::System::Action>);
            inst fn _ctor() = ".ctor";
            abstract(4) fn add_blockerClickedEvent(value: __il::Gc<crate::System::Action>);
            abstract(5) fn remove_blockerClickedEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
