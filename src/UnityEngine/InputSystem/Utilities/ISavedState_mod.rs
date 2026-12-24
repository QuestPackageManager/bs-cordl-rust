use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+ISavedState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "ISavedState", feature = "UnityEngine+InputSystem+Utilities+ISavedState")]
    interface ISavedState, contract = ISavedState_Methods {
        methods {
            virtual(1) fn RestoreSavedState();
            virtual(0) fn StaticDisposeCurrentState();
        }
    }
}
