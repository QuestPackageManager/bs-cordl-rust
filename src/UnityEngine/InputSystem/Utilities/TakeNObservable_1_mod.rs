use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+TakeNObservable_1")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "TakeNObservable`1", feature = "UnityEngine+InputSystem+Utilities+TakeNObservable_1")]
    class TakeNObservable_1<TValue>: __il::Il2CppObject {
        implements {
            crate::System::IObservable_1<TValue>,
        }
        fields {
            pub m_Source: __il::Gc<crate::System::IObservable_1<TValue>>,
            pub m_Count: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Utilities+TakeNObservable_1+Take")]
            pub Take = crate::UnityEngine::InputSystem::Utilities::TakeNObservable_1_Take<TValue>;
        }
        methods {
            ctor fn New(source: __il::Gc<crate::System::IObservable_1<TValue>>, count: i32);
            inst fn Subscribe(observer: __il::Gc<crate::System::IObserver_1<TValue>>) -> __il::Gc<crate::System::IDisposable>;
            inst fn _ctor(source: __il::Gc<crate::System::IObservable_1<TValue>>, count: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+TakeNObservable_1+Take")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "TakeNObservable`1/Take", feature = "UnityEngine+InputSystem+Utilities+TakeNObservable_1+Take")]
    class TakeNObservable_1_Take<TValue>: __il::Il2CppObject {
        implements {
            crate::System::IObserver_1<TValue>,
        }
        fields {
            pub m_Observer: __il::Gc<crate::System::IObserver_1<TValue>>,
            pub m_Remaining: i32,
        }
        methods {
            ctor fn New(observable: __il::Gc<crate::UnityEngine::InputSystem::Utilities::TakeNObservable_1<TValue>>, observer: __il::Gc<crate::System::IObserver_1<TValue>>);
            inst fn OnCompleted();
            inst fn OnError(error: __il::Gc<crate::System::Exception>);
            inst fn OnNext(evt: TValue);
            inst fn _ctor(observable: __il::Gc<crate::UnityEngine::InputSystem::Utilities::TakeNObservable_1<TValue>>, observer: __il::Gc<crate::System::IObserver_1<TValue>>) = ".ctor";
        }
    }
}
