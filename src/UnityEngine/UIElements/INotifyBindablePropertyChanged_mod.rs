use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+INotifyBindablePropertyChanged")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "INotifyBindablePropertyChanged", feature = "UnityEngine+UIElements+INotifyBindablePropertyChanged")]
    interface INotifyBindablePropertyChanged, contract = INotifyBindablePropertyChanged_Methods {
        methods {
            virtual(0) fn add_propertyChanged(value: __il::Gc<crate::System::EventHandler_1<crate::UnityEngine::UIElements::BindablePropertyChangedEventArgs>>);
            virtual(1) fn remove_propertyChanged(value: __il::Gc<crate::System::EventHandler_1<crate::UnityEngine::UIElements::BindablePropertyChangedEventArgs>>);
        }
    }
}
