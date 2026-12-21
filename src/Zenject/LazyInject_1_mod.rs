use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+LazyInject_1")]
cordl_type! {
    #[il2cpp("Zenject", "LazyInject`1", feature = "Zenject+LazyInject_1")]
    class LazyInject_1<T>: __il::Il2CppObject {
        implements {
            crate::Zenject::IValidatable,
        }
        fields {
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _context: __il::Gc<crate::Zenject::InjectContext>,
            pub _hasValue: bool,
            pub _value: T,
        }
        methods {
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, context: __il::Gc<crate::Zenject::InjectContext>);
            inst fn Zenject_IValidatable_Validate() = "Zenject.IValidatable.Validate";
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, context: __il::Gc<crate::Zenject::InjectContext>) = ".ctor";
            inst fn get_Value() -> T;
        }
    }
}
