use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ModalViewBase")]
cordl_type! {
    #[il2cpp("HMUI", "ModalViewBase", feature = "HMUI+ModalViewBase")]
    class ModalViewBase: crate::UnityEngine::MonoBehaviour {
        methods {
            virtual(7) fn Hide(animated: bool, finishedCallback: __il::Gc<crate::System::Action>);
            ctor fn New();
            virtual(6) fn Show(animated: bool, moveToCenter: bool, finishedCallback: __il::Gc<crate::System::Action>);
            inst fn _ctor() = ".ctor";
            virtual(4) fn add_blockerClickedEvent(value: __il::Gc<crate::System::Action>);
            virtual(5) fn remove_blockerClickedEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
