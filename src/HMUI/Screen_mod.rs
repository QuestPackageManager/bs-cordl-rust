use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+Screen")]
cordl_type! {
    #[il2cpp("HMUI", "Screen", feature = "HMUI+Screen")]
    class Screen: crate::HMUI::ScreenBase, marker = UnityObject {
        fields {
            pub _rootViewController: __il::Gc<crate::HMUI::ViewController>,
            pub _isBeingDestroyed: bool,
        }
        methods {
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetRootViewController(newRootViewController: __il::Gc<crate::HMUI::ViewController>, animationType: crate::HMUI::ViewController_AnimationType);
            inst fn TransitionCoroutine(newRootViewController: __il::Gc<crate::HMUI::ViewController>, animationType: crate::HMUI::ViewController_AnimationType) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
            inst fn get_isBeingDestroyed() -> bool;
        }
    }
}
