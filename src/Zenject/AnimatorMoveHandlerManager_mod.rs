use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+AnimatorMoveHandlerManager")]
cordl_type! {
    #[il2cpp("Zenject", "AnimatorMoveHandlerManager", feature = "Zenject+AnimatorMoveHandlerManager")]
    class AnimatorMoveHandlerManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _handlers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::IAnimatorMoveHandler>>>,
        }
        methods {
            inst fn Construct(handlers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::IAnimatorMoveHandler>>>);
            ctor fn New();
            inst fn OnAnimatorMove();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            static fn __zenInjectMethod0(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
