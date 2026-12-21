use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+SelectManyObservable_2")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "SelectManyObservable`2", feature = "UnityEngine+InputSystem+Utilities+SelectManyObservable_2")]
    class SelectManyObservable_2<TSource, TResult>: __il::Il2CppObject {
        implements {
            crate::System::IObservable_1<TResult>,
        }
        fields {
            pub m_Source: __il::Gc<crate::System::IObservable_1<TSource>>,
            pub m_Filter: __il::Gc<crate::System::Func_2<TSource, __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TResult>>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Utilities+SelectManyObservable_2+Select")]
            pub Select = crate::UnityEngine::InputSystem::Utilities::SelectManyObservable_2_Select<TSource, TResult>;
        }
        methods {
            ctor fn New(source: __il::Gc<crate::System::IObservable_1<TSource>>, filter: __il::Gc<crate::System::Func_2<TSource, __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TResult>>>>);
            inst fn Subscribe(observer: __il::Gc<crate::System::IObserver_1<TResult>>) -> __il::Gc<crate::System::IDisposable>;
            inst fn _ctor(source: __il::Gc<crate::System::IObservable_1<TSource>>, filter: __il::Gc<crate::System::Func_2<TSource, __il::Gc<crate::System::Collections::Generic::IEnumerable_1<TResult>>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+SelectManyObservable_2+Select")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "SelectManyObservable`2/Select", feature = "UnityEngine+InputSystem+Utilities+SelectManyObservable_2+Select")]
    class SelectManyObservable_2_Select<TSource, TResult>: __il::Il2CppObject {
        implements {
            crate::System::IObserver_1<TSource>,
        }
        fields {
            pub m_Observable: __il::Gc<crate::UnityEngine::InputSystem::Utilities::SelectManyObservable_2<TSource, TResult>>,
            pub m_Observer: __il::Gc<crate::System::IObserver_1<TResult>>,
        }
        methods {
            ctor fn New(observable: __il::Gc<crate::UnityEngine::InputSystem::Utilities::SelectManyObservable_2<TSource, TResult>>, observer: __il::Gc<crate::System::IObserver_1<TResult>>);
            inst fn OnCompleted();
            inst fn OnError(error: __il::Gc<crate::System::Exception>);
            inst fn OnNext(evt: TSource);
            inst fn _ctor(observable: __il::Gc<crate::UnityEngine::InputSystem::Utilities::SelectManyObservable_2<TSource, TResult>>, observer: __il::Gc<crate::System::IObserver_1<TResult>>) = ".ctor";
        }
    }
}
