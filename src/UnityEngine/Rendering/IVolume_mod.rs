use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IVolume")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IVolume", feature = "UnityEngine+Rendering+IVolume")]
    interface IVolume, contract = IVolume_Methods {
        methods {
            virtual(2) fn get_colliders() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Collider>>>;
            virtual(0) fn get_isGlobal() -> bool;
            virtual(1) fn set_isGlobal(value: bool);
        }
    }
}
