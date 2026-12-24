use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GenericSignal_1")]
cordl_type! {
    #[il2cpp("", "GenericSignal`1", feature = "GenericSignal_1")]
    class GenericSignal_1<T>: crate::GlobalNamespace::Signal, marker = UnityObject {
        fields {
            pub _floatEvent: __il::Gc<crate::System::Action_1<T>>,
        }
        methods {
            ctor fn New();
            virtual(4) fn Raise_0() = "Raise";
            inst fn Raise_T1(f: T) = "Raise";
            inst fn Subscribe(foo: __il::Gc<crate::System::Action_1<T>>);
            inst fn Unsubscribe(foo: __il::Gc<crate::System::Action_1<T>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
