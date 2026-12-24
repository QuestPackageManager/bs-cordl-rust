use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+INativeDisposable")]
cordl_type! {
    #[il2cpp("Unity.Collections", "INativeDisposable", feature = "Unity+Collections+INativeDisposable")]
    interface INativeDisposable, contract = INativeDisposable_Methods {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(0) fn Dispose(inputDeps: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
        }
    }
}
