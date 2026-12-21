use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameplayServerFiniteStateMachineFactory")]
cordl_type! {
    #[il2cpp("", "GameplayServerFiniteStateMachineFactory", feature = "GameplayServerFiniteStateMachineFactory")]
    class GameplayServerFiniteStateMachineFactory: __il::Il2CppObject {
        methods {
            static fn Create(initParams: crate::GlobalNamespace::GameplayServerFiniteStateMachine_InitParams) -> __il::Gc<crate::GlobalNamespace::GameplayServerFiniteStateMachine>;
        }
    }
}
