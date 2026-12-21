use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+AsyncLocalValueChangedArgs_1")]
cordl_type! {
    #[il2cpp("System.Threading", "AsyncLocalValueChangedArgs`1", feature = "System+Threading+AsyncLocalValueChangedArgs_1")]
    struct AsyncLocalValueChangedArgs_1<T> {
        fields {
            pub _PreviousValue_k__BackingField: T,
            pub _CurrentValue_k__BackingField: T,
            pub _ThreadContextChanged_k__BackingField: bool,
        }
        methods {
            inst fn _ctor(previousValue: T, currentValue: T, contextChanged: bool) = ".ctor";
            inst fn get_CurrentValue() -> T;
        }
    }
}
