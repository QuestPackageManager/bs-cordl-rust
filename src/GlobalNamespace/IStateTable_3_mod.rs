use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IStateTable_3")]
cordl_type! {
    #[il2cpp("", "IStateTable`3", feature = "IStateTable_3")]
    interface IStateTable_3<TStateTable, TType, TState>, contract = IStateTable_3_Methods {
        methods {
            virtual(3) fn ApplyDelta(delta: __il::ByRef<TStateTable>) -> TStateTable;
            virtual(2) fn GetDelta(stateTable: __il::ByRef<TStateTable>) -> TStateTable;
            virtual(4) fn GetSize() -> i32;
            virtual(0) fn GetState(_cordl_type: TType) -> TState;
            virtual(1) fn SetState(_cordl_type: TType, state: TState);
        }
    }
}
