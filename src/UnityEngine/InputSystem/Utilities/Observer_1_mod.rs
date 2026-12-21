use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Utilities+Observer_1")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Utilities", "Observer`1", feature = "UnityEngine+InputSystem+Utilities+Observer_1")]
    class Observer_1<TValue>: __il::Il2CppObject {
        implements {
            crate::System::IObserver_1<TValue>,
        }
        fields {
            pub m_OnNext: __il::Gc<crate::System::Action_1<TValue>>,
            pub m_OnCompleted: __il::Gc<crate::System::Action>,
        }
        methods {
            ctor fn New(onNext: __il::Gc<crate::System::Action_1<TValue>>, onCompleted: __il::Gc<crate::System::Action>);
            inst fn OnCompleted();
            inst fn OnError(error: __il::Gc<crate::System::Exception>);
            inst fn OnNext(evt: TValue);
            inst fn _ctor(onNext: __il::Gc<crate::System::Action_1<TValue>>, onCompleted: __il::Gc<crate::System::Action>) = ".ctor";
        }
    }
}
