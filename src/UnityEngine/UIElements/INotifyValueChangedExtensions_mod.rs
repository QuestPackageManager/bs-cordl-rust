use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+INotifyValueChangedExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "INotifyValueChangedExtensions", feature = "UnityEngine+UIElements+INotifyValueChangedExtensions")]
    class INotifyValueChangedExtensions: __il::Il2CppObject {
        methods {
            static fn RegisterValueChangedCallback<T>(control: __il::Gc<crate::UnityEngine::UIElements::INotifyValueChanged_1<T>>, callback: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<__il::Gc<crate::UnityEngine::UIElements::ChangeEvent_1<T>>>>) -> bool;
            static fn UnregisterValueChangedCallback<T>(control: __il::Gc<crate::UnityEngine::UIElements::INotifyValueChanged_1<T>>, callback: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<__il::Gc<crate::UnityEngine::UIElements::ChangeEvent_1<T>>>>) -> bool;
        }
    }
}
