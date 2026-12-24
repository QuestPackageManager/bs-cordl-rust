use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IObserver_1")]
cordl_type! {
    #[il2cpp("System", "IObserver`1", feature = "System+IObserver_1")]
    interface IObserver_1<T>, contract = IObserver_1_Methods {
        methods {
            virtual(2) fn OnCompleted();
            virtual(1) fn OnError(error: __il::Gc<crate::System::Exception>);
            virtual(0) fn OnNext(value: T);
        }
    }
}
