use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+Spinner")]
cordl_type! {
    #[il2cpp("Unity.Collections", "Spinner", feature = "Unity+Collections+Spinner")]
    struct Spinner {
        fields {
            pub m_Lock: i32,
        }
        methods {
            inst fn Acquire();
            inst fn Release();
            inst fn TryAcquire_0() -> bool = "TryAcquire";
            inst fn TryAcquire__cordl_bool1(spin: bool) -> bool = "TryAcquire";
        }
    }
}
