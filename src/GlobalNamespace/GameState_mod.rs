use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameState")]
cordl_type! {
    #[il2cpp("", "GameState", feature = "GameState")]
    class GameState: __il::Il2CppObject, contract = GameState_Methods {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub fsm: __il::Gc<crate::GlobalNamespace::GameplayServerFiniteStateMachine>,
        }
        methods {
            abstract(5) fn Dispose();
            abstract(6) fn Init();
            ctor fn New(fsm: __il::Gc<crate::GlobalNamespace::GameplayServerFiniteStateMachine>);
            virtual(7) fn OnExit();
            inst fn _ctor(fsm: __il::Gc<crate::GlobalNamespace::GameplayServerFiniteStateMachine>) = ".ctor";
        }
    }
}
