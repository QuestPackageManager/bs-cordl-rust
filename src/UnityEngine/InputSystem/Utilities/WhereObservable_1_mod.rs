use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+WhereObservable_1")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "WhereObservable`1", feature = "UnityEngine+InputSystem+Utilities+WhereObservable_1")]
    class WhereObservable_1<TValue>: __il::Il2CppObject {
        implements {
            crate::System::IObservable_1<TValue>,
        }
        fields {
            pub m_Source: __il::Gc<crate::System::IObservable_1<TValue>>,
            pub m_Predicate: __il::Gc<crate::System::Func_2<TValue, bool>>,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Utilities+WhereObservable_1+Where")]
            pub Where = crate::UnityEngine::InputSystem::Utilities::WhereObservable_1_Where<TValue>;
        }
        methods {
            ctor fn New(source: __il::Gc<crate::System::IObservable_1<TValue>>, predicate: __il::Gc<crate::System::Func_2<TValue, bool>>);
            inst fn Subscribe(observer: __il::Gc<crate::System::IObserver_1<TValue>>) -> __il::Gc<crate::System::IDisposable>;
            inst fn _ctor(source: __il::Gc<crate::System::IObservable_1<TValue>>, predicate: __il::Gc<crate::System::Func_2<TValue, bool>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+WhereObservable_1+Where")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "WhereObservable`1/Where", feature = "UnityEngine+InputSystem+Utilities+WhereObservable_1+Where")]
    class WhereObservable_1_Where<TValue>: __il::Il2CppObject {
        implements {
            crate::System::IObserver_1<TValue>,
        }
        fields {
            pub m_Observable: __il::Gc<crate::UnityEngine::InputSystem::Utilities::WhereObservable_1<TValue>>,
            pub m_Observer: __il::Gc<crate::System::IObserver_1<TValue>>,
        }
        methods {
            ctor fn New(observable: __il::Gc<crate::UnityEngine::InputSystem::Utilities::WhereObservable_1<TValue>>, observer: __il::Gc<crate::System::IObserver_1<TValue>>);
            inst fn OnCompleted();
            inst fn OnError(error: __il::Gc<crate::System::Exception>);
            inst fn OnNext(evt: TValue);
            inst fn _ctor(observable: __il::Gc<crate::UnityEngine::InputSystem::Utilities::WhereObservable_1<TValue>>, observer: __il::Gc<crate::System::IObserver_1<TValue>>) = ".ctor";
        }
    }
}
