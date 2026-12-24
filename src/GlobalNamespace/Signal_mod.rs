use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Signal")]
cordl_type! {
    #[il2cpp("", "Signal", feature = "Signal")]
    class Signal: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub _event: __il::Gc<crate::System::Action>,
        }
        methods {
            ctor fn New();
            virtual(4) fn Raise();
            inst fn Subscribe(foo: __il::Gc<crate::System::Action>);
            inst fn Unsubscribe(foo: __il::Gc<crate::System::Action>);
            inst fn _ctor() = ".ctor";
            inst fn add__event(value: __il::Gc<crate::System::Action>);
            inst fn remove__event(value: __il::Gc<crate::System::Action>);
        }
    }
}
