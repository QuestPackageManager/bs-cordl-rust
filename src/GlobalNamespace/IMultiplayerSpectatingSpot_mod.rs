use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IMultiplayerSpectatingSpot")]
cordl_type! {
    #[il2cpp("", "IMultiplayerSpectatingSpot", feature = "IMultiplayerSpectatingSpot")]
    interface IMultiplayerSpectatingSpot, contract = IMultiplayerSpectatingSpot_Methods {
        methods {
            virtual(6) fn SetIsObserved(isObserved: bool);
            virtual(0) fn add_hasBeenRemovedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IMultiplayerSpectatingSpot>>>);
            virtual(2) fn get_isMain() -> bool;
            virtual(3) fn get_observable() -> __il::Gc<crate::GlobalNamespace::IMultiplayerObservable>;
            virtual(5) fn get_spotName() -> __il::Gc<__il::Il2CppString>;
            virtual(4) fn get_transform() -> __il::Gc<crate::UnityEngine::Transform>;
            virtual(1) fn remove_hasBeenRemovedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::IMultiplayerSpectatingSpot>>>);
        }
    }
}
