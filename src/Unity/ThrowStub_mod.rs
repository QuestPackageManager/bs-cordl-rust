use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+ThrowStub")]
cordl_type! {
    #[il2cpp("Unity", "ThrowStub", feature = "Unity+ThrowStub")]
    class ThrowStub: crate::System::ObjectDisposedException {
        methods {
            static fn ThrowNotSupportedException();
        }
    }
}
