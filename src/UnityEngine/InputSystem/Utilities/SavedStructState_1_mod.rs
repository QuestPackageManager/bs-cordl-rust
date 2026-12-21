use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+SavedStructState_1")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "SavedStructState`1", feature = "UnityEngine+InputSystem+Utilities+SavedStructState_1")]
    class SavedStructState_1<T>: __il::Il2CppObject {
        implements {
            crate::UnityEngine::InputSystem::Utilities::ISavedState,
        }
        fields {
            pub m_State: T,
            pub m_RestoreAction: __il::Gc<crate::UnityEngine::InputSystem::Utilities::SavedStructState_1_TypedRestore<T>>,
            pub m_StaticDisposeCurrentState: __il::Gc<crate::System::Action>,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Utilities+SavedStructState_1+TypedRestore")]
            pub TypedRestore = crate::UnityEngine::InputSystem::Utilities::SavedStructState_1_TypedRestore<T>;
        }
        methods {
            ctor fn New(state: __il::ByRefMut<T>, restoreAction: __il::Gc<crate::UnityEngine::InputSystem::Utilities::SavedStructState_1_TypedRestore<T>>, staticDisposeCurrentState: __il::Gc<crate::System::Action>);
            inst fn RestoreSavedState();
            inst fn StaticDisposeCurrentState();
            inst fn _ctor(state: __il::ByRefMut<T>, restoreAction: __il::Gc<crate::UnityEngine::InputSystem::Utilities::SavedStructState_1_TypedRestore<T>>, staticDisposeCurrentState: __il::Gc<crate::System::Action>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+SavedStructState_1+TypedRestore")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "SavedStructState`1/TypedRestore", feature = "UnityEngine+InputSystem+Utilities+SavedStructState_1+TypedRestore")]
    class SavedStructState_1_TypedRestore<T>: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(state: __il::ByRefMut<T>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(state: __il::ByRefMut<T>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(state: __il::ByRefMut<T>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
