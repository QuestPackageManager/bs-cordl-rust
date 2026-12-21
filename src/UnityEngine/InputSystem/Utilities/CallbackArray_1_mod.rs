use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+CallbackArray_1")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "CallbackArray`1", feature = "UnityEngine+InputSystem+Utilities+CallbackArray_1")]
    struct CallbackArray_1<TDelegate> {
        fields {
            pub m_CannotMutateCallbacksArray: bool,
            pub m_Callbacks: crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<TDelegate>,
            pub m_CallbacksToAdd: crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<TDelegate>,
            pub m_CallbacksToRemove: crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<TDelegate>,
        }
        methods {
            inst fn AddCallback(dlg: TDelegate);
            inst fn Clear();
            inst fn LockForChanges();
            inst fn RemoveCallback(dlg: TDelegate);
            inst fn UnlockForChanges();
            inst fn get_Item(index: i32) -> TDelegate;
            inst fn get_length() -> i32;
        }
    }
}
