use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+ForDeviceEventObservable")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "ForDeviceEventObservable", feature = "UnityEngine+InputSystem+Utilities+ForDeviceEventObservable")]
    class ForDeviceEventObservable: __il::Il2CppObject {
        implements {
            crate::System::IObservable_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>,
        }
        fields {
            pub m_Source: __il::Gc<crate::System::IObservable_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>,
            pub m_Device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>,
            pub m_DeviceType: __il::Gc<crate::System::Type>,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Utilities+ForDeviceEventObservable+ForDevice")]
            pub ForDevice = crate::UnityEngine::InputSystem::Utilities::ForDeviceEventObservable_ForDevice;
        }
        methods {
            ctor fn New(source: __il::Gc<crate::System::IObservable_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>, deviceType: __il::Gc<crate::System::Type>, device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>);
            inst fn Subscribe(observer: __il::Gc<crate::System::IObserver_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>) -> __il::Gc<crate::System::IDisposable>;
            inst fn _ctor(source: __il::Gc<crate::System::IObservable_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>, deviceType: __il::Gc<crate::System::Type>, device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+ForDeviceEventObservable+ForDevice")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "ForDeviceEventObservable/ForDevice", feature = "UnityEngine+InputSystem+Utilities+ForDeviceEventObservable+ForDevice")]
    class ForDeviceEventObservable_ForDevice: __il::Il2CppObject {
        implements {
            crate::System::IObserver_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>,
        }
        fields {
            pub m_Observer: __il::Gc<crate::System::IObserver_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>,
            pub m_Device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>,
            pub m_DeviceType: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(deviceType: __il::Gc<crate::System::Type>, device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, observer: __il::Gc<crate::System::IObserver_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>);
            inst fn OnCompleted();
            inst fn OnError(error: __il::Gc<crate::System::Exception>);
            inst fn OnNext(value: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr);
            inst fn _ctor(deviceType: __il::Gc<crate::System::Type>, device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, observer: __il::Gc<crate::System::IObserver_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>) = ".ctor";
        }
    }
}
