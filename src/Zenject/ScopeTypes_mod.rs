use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ScopeTypes")]
cordl_type! {
    #[il2cpp("Zenject", "ScopeTypes")]
    enum ScopeTypes: i32 {
        Unset = 0i32,
        Transient = 1i32,
        Singleton = 2i32,
    }
}
