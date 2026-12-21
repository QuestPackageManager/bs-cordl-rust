use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputEventListener")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputEventListener", feature = "UnityEngine+InputSystem+LowLevel+InputEventListener")]
    struct InputEventListener, default = zeroed {
        implements {
            crate::System::IObservable_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+InputEventListener+DisposableObserver")]
            pub DisposableObserver = crate::UnityEngine::InputSystem::LowLevel::InputEventListener_DisposableObserver;
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+InputEventListener+ObserverState")]
            pub ObserverState = crate::UnityEngine::InputSystem::LowLevel::InputEventListener_ObserverState;
        }
        methods {
            inst fn Subscribe(observer: __il::Gc<crate::System::IObserver_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>) -> __il::Gc<crate::System::IDisposable>;
            static fn op_Addition(_cordl__: crate::UnityEngine::InputSystem::LowLevel::InputEventListener, callback: __il::Gc<crate::System::Action_2<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, __il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>) -> crate::UnityEngine::InputSystem::LowLevel::InputEventListener;
            static fn op_Subtraction(_cordl__: crate::UnityEngine::InputSystem::LowLevel::InputEventListener, callback: __il::Gc<crate::System::Action_2<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, __il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>) -> crate::UnityEngine::InputSystem::LowLevel::InputEventListener;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputEventListener+DisposableObserver"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputEventListener/DisposableObserver", feature = "UnityEngine+InputSystem+LowLevel+InputEventListener+DisposableObserver")]
    class InputEventListener_DisposableObserver: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub observer: __il::Gc<crate::System::IObserver_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>,
        }
        methods {
            inst fn Dispose();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputEventListener+ObserverState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputEventListener/ObserverState", feature = "UnityEngine+InputSystem+LowLevel+InputEventListener+ObserverState")]
    class InputEventListener_ObserverState: __il::Il2CppObject {
        fields {
            pub observers: crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<__il::Gc<crate::System::IObserver_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>>,
            pub onEventDelegate: __il::Gc<crate::System::Action_2<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, __il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>,
        }
        methods {
            ctor fn New();
            inst fn __ctor_b__2_0(eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) = "<.ctor>b__2_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
