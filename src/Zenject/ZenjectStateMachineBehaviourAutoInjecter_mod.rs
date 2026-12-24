use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ZenjectStateMachineBehaviourAutoInjecter")]
cordl_type! {
    #[il2cpp("Zenject", "ZenjectStateMachineBehaviourAutoInjecter", feature = "Zenject+ZenjectStateMachineBehaviourAutoInjecter")]
    class ZenjectStateMachineBehaviourAutoInjecter: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _animator: __il::Gc<crate::UnityEngine::Animator>,
        }
        methods {
            inst fn Construct(container: __il::Gc<crate::Zenject::DiContainer>);
            ctor fn New();
            inst fn Start();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            static fn __zenInjectMethod0(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
