use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SignalDeclarationAsyncInitializer")]
cordl_type! {
    #[il2cpp("Zenject", "SignalDeclarationAsyncInitializer", feature = "Zenject+SignalDeclarationAsyncInitializer")]
    class SignalDeclarationAsyncInitializer: __il::Il2CppObject {
        implements {
            crate::Zenject::IInitializable,
        }
        fields {
            pub _tickManager: __il::Gc<crate::Zenject::LazyInject_1<__il::Gc<crate::Zenject::TickableManager>>>,
            pub _declarations: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::SignalDeclaration>>>,
        }
        methods {
            inst fn Initialize();
            ctor fn New(declarations: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::SignalDeclaration>>>, tickManager: __il::Gc<crate::Zenject::LazyInject_1<__il::Gc<crate::Zenject::TickableManager>>>);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(declarations: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::SignalDeclaration>>>, tickManager: __il::Gc<crate::Zenject::LazyInject_1<__il::Gc<crate::Zenject::TickableManager>>>) = ".ctor";
        }
    }
}
