use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+RunnableContext")]
cordl_type! {
    #[il2cpp("Zenject", "RunnableContext", feature = "Zenject+RunnableContext")]
    class RunnableContext: crate::Zenject::Context, contract = RunnableContext_Methods, marker = UnityObject {
        fields {
            pub _autoRun: bool,
            pub _Initialized_k__BackingField: bool,
        }
        methods {
            static fn CreateComponent<T>(gameObject: __il::Gc<crate::UnityEngine::GameObject>) -> T;
            inst fn Initialize();
            ctor fn New();
            static fn NoDomainReloadInit();
            virtual(8) fn Run();
            abstract(9) fn RunInternal();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
            inst fn get_Initialized() -> bool;
            inst fn set_Initialized(value: bool);
        }
    }
}
