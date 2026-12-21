use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ObservableVariable_1")]
cordl_type! {
    #[il2cpp("", "ObservableVariable`1", feature = "ObservableVariable_1")]
    class ObservableVariable_1<T>: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IObservableChange,
            crate::GlobalNamespace::IValue_1<T>,
        }
        fields {
            pub didChangeEvent: __il::Gc<crate::System::Action>,
            pub _value: T,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_didChangeEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_value() -> T;
            static fn op_Implicit(obj: __il::Gc<crate::GlobalNamespace::ObservableVariable_1<T>>) -> T;
            inst fn remove_didChangeEvent(value: __il::Gc<crate::System::Action>);
            inst fn set_value(value: T);
        }
    }
}
