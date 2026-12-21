use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IObservable_1")]
cordl_type! {
    #[il2cpp("System", "IObservable`1", feature = "System+IObservable_1")]
    interface IObservable_1<T> {
        methods {
            virtual(0) fn Subscribe(observer: __il::Gc<crate::System::IObserver_1<T>>) -> __il::Gc<crate::System::IDisposable>;
        }
    }
}
